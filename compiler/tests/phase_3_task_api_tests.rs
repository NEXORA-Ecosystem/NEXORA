use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static SERVER_LOCK: Mutex<()> = Mutex::new(());

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_nxlc")
}

struct TempProject {
    path: PathBuf,
}

impl TempProject {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as u64)
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!(
            "nxl_phase3_task_api_{}_{}_{}",
            std::process::id(),
            nanos,
            std::thread::current().name().unwrap_or("test")
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp project");
        copy_dir(&example_root(), &path);
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn example_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("compiler crate has a repository parent")
        .join("examples")
        .join("task-management-api")
}

fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("create destination directory");
    for entry in fs::read_dir(src).expect("read example directory") {
        let entry = entry.expect("directory entry");
        let target = dst.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).expect("copy example file");
        }
    }
}

fn combined(output: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn run_cli(dir: &Path, args: &[&str]) -> String {
    let output = Command::new(bin())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("spawn nxlc");
    let text = combined(&output);
    assert!(output.status.success(), "nxlc {:?} failed:\n{}", args, text);
    text
}

fn pick_free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    let port = listener.local_addr().expect("local address").port();
    drop(listener);
    port
}

fn rewrite_port(dir: &Path, port: u16) {
    let manifest = dir.join("nxl.toml");
    let original = fs::read_to_string(&manifest).expect("read nxl.toml");
    let replacement = format!("port = {}", port);
    let mut updated = String::new();
    let mut replaced = false;
    for line in original.lines() {
        if line.trim_start().starts_with("port = ") {
            updated.push_str(&replacement);
            replaced = true;
        } else {
            updated.push_str(line);
        }
        updated.push('\n');
    }
    assert!(replaced, "nxl.toml did not contain a web port");
    assert!(updated.contains(&replacement));
    fs::write(&manifest, updated).expect("write nxl.toml");
}

fn spawn_server(dir: &Path, port: u16) -> Child {
    let mut server = Command::new(bin())
        .arg("serve")
        .current_dir(dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn nxlc serve");
    let addr = format!("127.0.0.1:{}", port);
    let mut up = false;
    for _ in 0..80 {
        if TcpStream::connect(&addr).is_ok() {
            up = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    if !up {
        let _ = server.kill();
        let _ = server.wait();
    }
    assert!(up, "nxlc serve never listened on {}", addr);
    server
}

fn stop_server(mut server: Child) {
    let _ = server.kill();
    let _ = server.wait();
}

fn http_request(
    port: u16,
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
) -> (u16, String, String) {
    let addr = format!("127.0.0.1:{}", port);
    let mut stream = TcpStream::connect(&addr).expect("connect to nxlc serve");
    let payload = body.unwrap_or("");
    let mut head = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
        method, target, addr
    );
    for (name, value) in headers {
        head.push_str(&format!("{}: {}\r\n", name, value));
    }
    head.push_str(&format!("Content-Length: {}\r\n\r\n", payload.len()));

    stream
        .write_all(head.as_bytes())
        .expect("send request head");
    stream
        .write_all(payload.as_bytes())
        .expect("send request body");
    let mut raw = String::new();
    stream.read_to_string(&mut raw).expect("read response");

    let (response_head, response_body) = raw.split_once("\r\n\r\n").unwrap_or((raw.as_str(), ""));
    let status = response_head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok())
        .expect("parse HTTP status");
    (
        status,
        response_head.to_ascii_lowercase(),
        response_body.to_string(),
    )
}

fn json_string(body: &str, key: &str) -> String {
    let needle = format!("\"{}\":\"", key);
    let start = body
        .find(&needle)
        .unwrap_or_else(|| panic!("missing JSON string key {} in {}", key, body));
    let rest = &body[start + needle.len()..];
    let end = rest.find('"').expect("unterminated JSON string");
    rest[..end].to_string()
}

fn setup_project(port: u16) -> TempProject {
    let project = TempProject::new();
    rewrite_port(project.path(), port);
    let create = run_cli(project.path(), &["db:create"]);
    assert!(create.contains("Created database"));
    let migrate = run_cli(project.path(), &["db:migrate"]);
    assert!(migrate.contains("0001_create_tasks.sql"));
    project
}

#[test]
fn crud_query_parameters_validation_and_headers_over_real_http() {
    let _guard = SERVER_LOCK.lock().unwrap();
    let port = pick_free_port();
    let project = setup_project(port);
    let server = spawn_server(project.path(), port);
    let json_header = [("Content-Type", "application/json")];

    let (status, headers, body) = http_request(
        port,
        "POST",
        "/api/tasks",
        &json_header,
        Some("{\"title\":\"Write Phase 3 report\",\"description\":\"Capture evidence\",\"completed\":false}"),
    );
    assert_eq!(status, 201, "create response: {}", body);
    assert!(headers.contains("content-type: application/json"));
    assert!(headers.contains("x-task-id"));
    let first_id = json_string(&body, "id");
    assert!(body.contains("Write Phase 3 report"));

    let (status, _, body) = http_request(
        port,
        "POST",
        "/api/tasks",
        &json_header,
        Some("{\"title\":\"Review evidence\",\"description\":\"Second task\",\"completed\":true}"),
    );
    assert_eq!(status, 201, "second create response: {}", body);
    let second_id = json_string(&body, "id");
    assert_ne!(first_id, second_id);

    let (status, headers, body) = http_request(port, "GET", "/api/tasks", &[], None);
    assert_eq!(status, 200, "list response: {}", body);
    assert!(headers.contains("x-status-filter: all"));
    assert!(body.contains("Write Phase 3 report"));
    assert!(body.contains("Review evidence"));

    let (status, headers, body) =
        http_request(port, "GET", "/api/tasks?status=open&limit=1", &[], None);
    assert_eq!(status, 200, "open list response: {}", body);
    assert!(headers.contains("x-status-filter: open"));
    assert!(body.contains("Write Phase 3 report"));
    assert!(!body.contains("Review evidence"));

    let (status, _, body) = http_request(port, "GET", "/api/tasks?status=done", &[], None);
    assert_eq!(status, 200, "done list response: {}", body);
    assert!(body.contains("Review evidence"));
    assert!(!body.contains("Write Phase 3 report"));

    let target = format!("/api/tasks/{}", first_id);
    let (status, headers, body) = http_request(port, "GET", &target, &[], None);
    assert_eq!(status, 200, "retrieve response: {}", body);
    assert!(headers.contains(format!("x-task-id: {}", first_id).as_str()));
    assert!(body.contains("Capture evidence"));

    let update_target = format!("/api/tasks/{}/update", first_id);
    let (status, headers, body) = http_request(
        port,
        "POST",
        &update_target,
        &json_header,
        Some("{\"title\":\"Write Phase 3 report\",\"description\":\"Evidence captured\",\"completed\":true}"),
    );
    assert_eq!(status, 200, "update response: {}", body);
    assert!(headers.contains(format!("x-task-id: {}", first_id).as_str()));

    let (status, _, body) = http_request(port, "GET", &target, &[], None);
    assert_eq!(status, 200, "retrieve after update: {}", body);
    assert!(body.contains("Evidence captured"));
    assert!(body.contains("\"completed\":\"1\""));

    let delete_target = format!("/api/tasks/{}/delete", second_id);
    let (status, headers, body) = http_request(port, "POST", &delete_target, &[], None);
    assert_eq!(status, 200, "delete response: {}", body);
    assert!(headers.contains(format!("x-task-id: {}", second_id).as_str()));
    let (status, _, body) =
        http_request(port, "GET", &format!("/api/tasks/{}", second_id), &[], None);
    assert_eq!(status, 404, "retrieve after delete: {}", body);
    assert!(body.contains("no such task"));

    let (status, _, body) = http_request(
        port,
        "POST",
        "/api/tasks",
        &json_header,
        Some("{\"title\":\"   \"}"),
    );
    assert_eq!(status, 400, "empty title response: {}", body);
    assert!(body.contains("title is required"));

    let (status, _, body) = http_request(port, "GET", "/api/tasks?limit=abc", &[], None);
    assert_eq!(status, 400, "bad limit response: {}", body);
    assert!(body.contains("limit must be an integer"));

    let (status, _, body) = http_request(port, "GET", "/api/tasks?status=bogus", &[], None);
    assert_eq!(status, 400, "bad status response: {}", body);
    assert!(body.contains("status must be all, open or done"));

    let (status, _, body) = http_request(port, "GET", "/api/tasks?limit=0", &[], None);
    assert_eq!(status, 400, "limit too small response: {}", body);
    assert!(body.contains("limit must be at least 1"));

    let (status, _, body) = http_request(port, "GET", "/api/tasks?limit=101", &[], None);
    assert_eq!(status, 400, "limit too large response: {}", body);
    assert!(body.contains("limit must be at most 100"));

    let (status, _, body) = http_request(port, "GET", "/api/tasks?limit=-1", &[], None);
    assert_eq!(status, 400, "negative limit response: {}", body);
    assert!(body.contains("limit must be at least 1"));

    let (status, _, body) = http_request(
        port,
        "POST",
        "/api/tasks",
        &json_header,
        Some("{\"title\":\"Broken\","),
    );
    assert_eq!(status, 400, "malformed json create response: {}", body);
    assert!(body.contains("invalid request body"));

    let (status, _, body) = http_request(
        port,
        "POST",
        &update_target,
        &json_header,
        Some("{\"title\":"),
    );
    assert_eq!(status, 400, "malformed json update response: {}", body);
    assert!(body.contains("invalid request body"));

    stop_server(server);
}

#[test]
fn records_persist_across_cli_server_restarts() {
    let _guard = SERVER_LOCK.lock().unwrap();
    let first_port = pick_free_port();
    let project = setup_project(first_port);

    let first_server = spawn_server(project.path(), first_port);
    let (status, headers, body) = http_request(
        first_port,
        "POST",
        "/api/tasks",
        &[("Content-Type", "application/json")],
        Some("{\"title\":\"Persistent task\",\"description\":\"Survives restart\"}"),
    );
    assert_eq!(status, 201, "create before restart: {}", body);
    let id = json_string(&body, "id");
    assert!(headers.contains("x-task-id"));
    stop_server(first_server);

    let second_port = pick_free_port();
    rewrite_port(project.path(), second_port);
    let second_server = spawn_server(project.path(), second_port);
    let (status, _, body) =
        http_request(second_port, "GET", &format!("/api/tasks/{}", id), &[], None);
    assert_eq!(status, 200, "retrieve after restart: {}", body);
    assert!(body.contains("Persistent task"));
    assert!(body.contains("Survives restart"));
    stop_server(second_server);

    let status = run_cli(project.path(), &["db:status"]);
    assert!(status.contains("applied in batch 1"));
    assert!(project
        .path()
        .join("database")
        .join("tasks.sqlite")
        .is_file());
}

#[test]
fn migrations_are_repeatable_from_clean_project_setup() {
    let _guard = SERVER_LOCK.lock().unwrap();
    let project = TempProject::new();

    let create = run_cli(project.path(), &["db:create"]);
    assert!(create.contains("Created database"));
    let migrate = run_cli(project.path(), &["db:migrate"]);
    assert!(migrate.contains("0001_create_tasks.sql"));
    let status = run_cli(project.path(), &["db:status"]);
    assert!(status.contains("applied in batch 1"));
    let second = run_cli(project.path(), &["db:migrate"]);
    assert!(second.contains("nothing to migrate"));
    assert!(project
        .path()
        .join("database")
        .join("tasks.sqlite")
        .is_file());
}

#[test]
fn failed_update_rolls_back_without_partial_changes() {
    let _guard = SERVER_LOCK.lock().unwrap();
    let port = pick_free_port();
    let project = setup_project(port);
    let server = spawn_server(project.path(), port);
    let json_header = [("Content-Type", "application/json")];

    let (status, _, body) = http_request(
        port,
        "POST",
        "/api/tasks",
        &json_header,
        Some(
            "{\"title\":\"Rollback probe\",\"description\":\"Before failure\",\"completed\":false}",
        ),
    );
    assert_eq!(status, 201, "create response: {}", body);
    let id = json_string(&body, "id");

    let conn = nxl_compiler::ndb::connect(project.path())
        .expect("open SQLite connection for failure injection");
    conn.execute_batch(
        "CREATE TRIGGER fail_task_event_update BEFORE INSERT ON task_events \
         BEGIN SELECT RAISE(ABORT, 'forced rollback test'); END;",
    )
    .expect("install controlled failure trigger");

    let update_target = format!("/api/tasks/{}/update", id);
    let (status, _, body) = http_request(
        port,
        "POST",
        &update_target,
        &json_header,
        Some(
            "{\"title\":\"Rollback probe\",\"description\":\"Partial change\",\"completed\":true}",
        ),
    );
    assert_eq!(status, 500, "injected failure response: {}", body);
    assert!(body.contains("database error"));

    let target = format!("/api/tasks/{}", id);
    let (status, _, body) = http_request(port, "GET", &target, &[], None);
    assert_eq!(status, 200, "read-back after rollback: {}", body);
    assert!(body.contains("Before failure"));
    assert!(body.contains("\"completed\":\"0\""));
    assert!(!body.contains("Partial change"));

    let events: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM task_events WHERE task_id = ? AND action = 'updated'",
            [id.as_str()],
            |row| row.get(0),
        )
        .expect("count event rows after rollback");
    assert_eq!(events, 0, "no partial audit row should be committed");

    conn.execute_batch("DROP TRIGGER fail_task_event_update;")
        .expect("remove controlled failure trigger");

    let (status, _, body) = http_request(
        port,
        "POST",
        &update_target,
        &json_header,
        Some(
            "{\"title\":\"Rollback probe\",\"description\":\"After recovery\",\"completed\":true}",
        ),
    );
    assert_eq!(status, 200, "update after trigger removal: {}", body);

    let (status, _, body) = http_request(port, "GET", &target, &[], None);
    assert_eq!(status, 200, "read-back after recovery: {}", body);
    assert!(body.contains("After recovery"));
    assert!(body.contains("\"completed\":\"1\""));

    let events: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM task_events WHERE task_id = ? AND action = 'updated'",
            [id.as_str()],
            |row| row.get(0),
        )
        .expect("count event rows after recovery");
    assert_eq!(
        events, 1,
        "recovered update should commit exactly one audit row"
    );

    let (status, _, body) = http_request(port, "GET", "/api/tasks", &[], None);
    assert_eq!(status, 200, "database should remain usable: {}", body);
    assert!(body.contains("Rollback probe"));

    stop_server(server);
}

#[test]
fn invalid_ids_produce_structured_client_errors() {
    let _guard = SERVER_LOCK.lock().unwrap();
    let port = pick_free_port();
    let project = setup_project(port);
    let server = spawn_server(project.path(), port);
    let json_header = [("Content-Type", "application/json")];

    let (status, _, body) = http_request(
        port,
        "POST",
        "/api/tasks",
        &json_header,
        Some("{\"title\":\"Valid task\",\"description\":\"Control record\"}"),
    );
    assert_eq!(status, 201, "control create response: {}", body);
    let valid_id = json_string(&body, "id");

    for raw_id in ["not-a-number", "0", "-1", "9223372036854775808"] {
        let target = format!("/api/tasks/{}", raw_id);
        let (status, _, body) = http_request(port, "GET", &target, &[], None);
        assert_eq!(status, 404, "GET invalid id {}: {}", raw_id, body);
        assert!(
            body.contains("no such task"),
            "GET invalid id {}: {}",
            raw_id,
            body
        );

        let update_target = format!("{}/update", target);
        let (status, _, body) = http_request(
            port,
            "POST",
            &update_target,
            &json_header,
            Some("{\"title\":\"Should not apply\",\"description\":\"Should not apply\"}"),
        );
        assert_eq!(status, 404, "update invalid id {}: {}", raw_id, body);
        assert!(
            body.contains("no such task"),
            "update invalid id {}: {}",
            raw_id,
            body
        );

        let delete_target = format!("{}/delete", target);
        let (status, _, body) = http_request(port, "POST", &delete_target, &[], None);
        assert_eq!(status, 404, "delete invalid id {}: {}", raw_id, body);
        assert!(
            body.contains("no such task"),
            "delete invalid id {}: {}",
            raw_id,
            body
        );
    }

    let (status, _, body) = http_request(port, "GET", "/api/tasks/", &[], None);
    assert_eq!(status, 404, "empty id segment: {}", body);
    assert!(
        !body.contains("Internal Server Error"),
        "empty id segment: {}",
        body
    );

    let (status, _, body) =
        http_request(port, "GET", &format!("/api/tasks/{}", valid_id), &[], None);
    assert_eq!(status, 200, "valid task should remain readable: {}", body);
    assert!(body.contains("Valid task"));

    stop_server(server);
}
