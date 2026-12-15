//! Programme B, Phase 2 — NXL-authored HTTP handlers executed by the NUF
//! server.
//!
//! A `[[route]]` whose `handler` key names an `.nxl` program executes that
//! program once per request: the request arrives as an ordinary map (the
//! `std::nuf` shape plus the route parameters the manifest bound via
//! `params`), the handler returns the response as an ordinary map, and the
//! framework converts it to a real HTTP response. These tests drive the
//! real server over real sockets.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use nxl_compiler::web::{Site, SiteContext};

// ── Temporary handler projects ────────────────────────────────────────────────

fn tmpdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nxl_p2_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("handlers")).unwrap();
    std::fs::create_dir_all(dir.join("database")).unwrap();
    dir
}

/// A project whose every route is an NXL handler. `routes` is a list of
/// (method, path, handler file) triples.
fn project(tag: &str, routes: &[(&str, &str, &str)]) -> PathBuf {
    let dir = tmpdir(tag);
    let mut manifest = String::from("[package]\nname = \"fixture\"\n\n");
    for (method, path, file) in routes {
        manifest.push_str(&format!(
            "[[route]]\nmethod = \"{method}\"\npath = \"{path}\"\nhandler = \"{file}\"\n\n"
        ));
    }
    std::fs::write(dir.join("nxl.toml"), manifest).unwrap();
    dir
}

/// A project serving one handler; writes the handler source into
/// `handlers/` and returns the project dir.
fn project_with(tag: &str, method: &str, path: &str, file: &str, source: &str) -> PathBuf {
    let dir = project(tag, &[(method, path, file)]);
    std::fs::write(dir.join(file), source).unwrap();
    dir
}

// ── Raw HTTP over a fresh server for `dir` ───────────────────────────────────

fn http_request(
    dir: &Path,
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
) -> (String, String) {
    let app = nxl_compiler::web::build_app(Arc::new(SiteContext::new(
        dir.to_path_buf(),
        Site::load(dir).unwrap().unwrap(),
    )));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let router = app.into_router();
    let task = runtime.spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    std::thread::sleep(Duration::from_millis(250));

    let payload = body.unwrap_or("");
    let mut head = format!("{method} {target} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n");
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str(&format!("Content-Length: {}\r\n\r\n", payload.len()));
    let mut stream = TcpStream::connect(&addr).expect("connect");
    stream.write_all(head.as_bytes()).unwrap();
    stream.write_all(payload.as_bytes()).unwrap();
    let mut raw = String::new();
    stream.read_to_string(&mut raw).unwrap();

    task.abort();
    runtime.shutdown_timeout(Duration::from_millis(100));

    raw.split_once("\r\n\r\n")
        .map(|(head, body)| (head.to_owned(), body.to_owned()))
        .unwrap_or((raw.as_str().to_owned(), String::new()))
}

fn status_of(head: &str) -> u16 {
    head.split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0)
}

fn header_value(head: &str, name: &str) -> Option<String> {
    head.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim()
            .eq_ignore_ascii_case(name)
            .then(|| value.trim().to_owned())
    })
}

// ── A handler that answers 200 with JSON ─────────────────────────────────────

const LIST: &str = r#"import std.nuf;

fn handler(request) {
    return std.nuf.json_response(200, {"learners": ["ada", "grace"]});
}
"#;

#[test]
fn a_handler_route_answers_a_real_http_request() {
    let dir = project_with("list", "GET", "/api/learners", "handlers/list.nxl", LIST);
    let (head, body) = http_request(&dir, "GET", "/api/learners", &[], None);
    assert_eq!(status_of(&head), 200, "{head}");
    assert_eq!(
        header_value(&head, "content-type").as_deref(),
        Some("application/json; charset=utf-8"),
        "{head}"
    );
    assert_eq!(body, "{\"learners\":[\"ada\",\"grace\"]}");
}

// ── Request data reaches the handler ──────────────────────────────────────────

#[test]
fn route_parameter_query_header_and_cookie_reach_the_handler() {
    let dir = project_with(
        "echo",
        "GET",
        "/echo/:id",
        "handlers/echo.nxl",
        r#"import std.collections;
import std.nuf;

fn handler(request) {
    return std.nuf.json_response(200, {
        "id": collections.get(request.params, "id"),
        "verbose": collections.get(request.query, "verbose"),
        "trace": collections.get(request.headers, "x-trace-id"),
        "theme": collections.get(request.cookies, "theme"),
    });
}
"#,
    );
    let (head, body) = http_request(
        &dir,
        "GET",
        "/echo/42?verbose=yes",
        &[
            ("x-trace-id", "abc123"),
            ("Cookie", "theme=dark; other=light"),
        ],
        None,
    );
    assert_eq!(status_of(&head), 200, "{head}");
    assert!(body.contains("\"id\":\"42\""), "{body}");
    assert!(body.contains("\"verbose\":\"yes\""), "{body}");
    assert!(body.contains("\"trace\":\"abc123\""), "{body}");
    assert!(body.contains("\"theme\":\"dark\""), "{body}");
}

#[test]
fn a_json_body_reaches_the_handler() {
    let dir = project_with(
        "create",
        "POST",
        "/api/learners",
        "handlers/create.nxl",
        r#"import std.collections;
import std.nuf;

fn handler(request) {
    let input = std.nuf.json_body(request);
    return std.nuf.json_response(201, { "name": collections.get(input, "name") });
}
"#,
    );
    let (head, body) = http_request(
        &dir,
        "POST",
        "/api/learners",
        &[("Content-Type", "application/json")],
        Some("{\"name\":\"ada\"}"),
    );
    assert_eq!(status_of(&head), 201, "{head}");
    assert_eq!(body, "{\"name\":\"ada\"}");
}

// ── Error safety: nothing internal reaches the client ─────────────────────────

#[test]
fn an_exception_inside_the_handler_returns_a_bare_500() {
    let dir = project_with(
        "boom",
        "GET",
        "/boom",
        "handlers/boom.nxl",
        r#"fn handler(request) {
    let secret = "hunter2";
    throw secret;
}
"#,
    );
    let (head, body) = http_request(&dir, "GET", "/boom", &[], None);
    assert_eq!(status_of(&head), 500, "{head}");
    assert_eq!(body, "Internal Server Error");
    assert!(!body.contains("hunter2"), "{body}");
}

#[test]
fn a_handler_fault_never_leaks_its_message() {
    let dir = project_with(
        "leak",
        "GET",
        "/leak",
        "handlers/leak.nxl",
        r#"fn handler(request) {
    let message = "SELECT * FROM users WHERE token = 'sekret'";
    throw message;
}
"#,
    );
    let (head, body) = http_request(&dir, "GET", "/leak", &[], None);
    assert_eq!(status_of(&head), 500, "{head}");
    assert!(!body.contains("sekret"), "{body}");
    assert_eq!(body, "Internal Server Error");
}

#[test]
fn a_non_map_return_returns_a_bare_500() {
    let dir = project_with(
        "bad_return",
        "GET",
        "/bad",
        "handlers/bad.nxl",
        r#"fn handler(request) {
    return 42;
}
"#,
    );
    let (head, body) = http_request(&dir, "GET", "/bad", &[], None);
    assert_eq!(status_of(&head), 500, "{head}");
    assert_eq!(body, "Internal Server Error");
}

#[test]
fn an_out_of_range_status_returns_a_bare_500() {
    let dir = project_with(
        "bad_status",
        "GET",
        "/status",
        "handlers/status.nxl",
        r#"fn handler(request) {
    return {"status": 99, "body": "nope"};
}
"#,
    );
    let (head, body) = http_request(&dir, "GET", "/status", &[], None);
    assert_eq!(status_of(&head), 500, "{head}");
    assert_eq!(body, "Internal Server Error");
}

#[test]
fn an_unknown_response_key_returns_a_bare_500() {
    let dir = project_with(
        "unknown_key",
        "GET",
        "/typo",
        "handlers/typo.nxl",
        r#"fn handler(request) {
    return {"staus": 200, "body": "ok"};
}
"#,
    );
    let (head, body) = http_request(&dir, "GET", "/typo", &[], None);
    assert_eq!(status_of(&head), 500, "{head}");
    assert_eq!(body, "Internal Server Error");
}

#[test]
fn a_handler_that_does_not_compile_returns_a_bare_500() {
    let dir = project_with(
        "broken",
        "GET",
        "/broken",
        "handlers/broken.nxl",
        "fn handler(request) {\n    this is not valid nxl\n}\n",
    );
    let (head, body) = http_request(&dir, "GET", "/broken", &[], None);
    assert_eq!(status_of(&head), 500, "{head}");
    assert_eq!(body, "Internal Server Error");
}

#[test]
fn a_missing_handler_file_returns_a_bare_500() {
    let dir = project("missing", &[("GET", "/nothing", "handlers/missing.nxl")]);
    let (head, body) = http_request(&dir, "GET", "/nothing", &[], None);
    assert_eq!(status_of(&head), 500, "{head}");
    assert_eq!(body, "Internal Server Error");
}

#[test]
fn a_handler_without_the_handler_function_returns_a_bare_500() {
    let dir = project_with(
        "no_handler",
        "GET",
        "/missing",
        "handlers/missing.nxl",
        r#"fn main() {
    print("hello");
}
"#,
    );
    let (head, body) = http_request(&dir, "GET", "/missing", &[], None);
    assert_eq!(status_of(&head), 500, "{head}");
    assert_eq!(body, "Internal Server Error");
}

// ── The handler validates its own input ───────────────────────────────────────

#[test]
fn the_handler_can_answer_with_its_own_status_and_error_body() {
    let dir = project_with(
        "validate_input",
        "POST",
        "/api/learners",
        "handlers/create.nxl",
        r#"import std.collections;
import std.nuf;

fn handler(request) {
    let mut result = std.nuf.json_response(500, { "error": "unexpected" });
    try {
        let input = std.nuf.json_body(request);
        let name = collections.get(input, "name");
        result = std.nuf.json_response(201, { "name": name });
    } catch error {
        result = std.nuf.error_response(400, "expected a JSON body with a 'name'");
    }
    return result;
}
"#,
    );
    let (head, body) = http_request(&dir, "POST", "/api/learners", &[], Some("not json"));
    assert_eq!(status_of(&head), 400, "{head}");
    assert_eq!(body, "{\"error\":\"expected a JSON body with a 'name'\"}");
}

// ── Route declaration errors ──────────────────────────────────────────────────

#[test]
fn a_route_with_both_page_and_handler_is_rejected() {
    let dir = tmpdir("both");
    std::fs::write(
        dir.join("nxl.toml"),
        "[package]\nname = \"fixture\"\n\n[[route]]\nmethod = \"GET\"\npath = \"/\"\npage = \"index.nxlhtml\"\nhandler = \"handlers/index.nxl\"\n",
    )
    .unwrap();
    let error = nxl_compiler::web::Site::load(&dir).unwrap_err();
    assert!(
        error.message.contains("both `page` and `handler`"),
        "{error}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_handler_path_that_escapes_the_project_is_rejected() {
    let dir = tmpdir("escape");
    std::fs::write(
        dir.join("nxl.toml"),
        "[package]\nname = \"fixture\"\n\n[[route]]\nmethod = \"GET\"\npath = \"/\"\nhandler = \"../outside.nxl\"\n",
    )
    .unwrap();
    let error = nxl_compiler::web::Site::load(&dir).unwrap_err();
    assert!(error.message.contains("relative path"), "{error}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_handler_that_is_not_nxl_is_rejected() {
    let dir = tmpdir("not_nxl");
    std::fs::write(
        dir.join("nxl.toml"),
        "[package]\nname = \"fixture\"\n\n[[route]]\nmethod = \"GET\"\npath = \"/\"\nhandler = \"handlers/page.nxlhtml\"\n",
    )
    .unwrap();
    let error = nxl_compiler::web::Site::load(&dir).unwrap_err();
    assert!(
        error.message.contains("must be an `.nxl` program"),
        "{error}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn validate_on_a_handler_route_is_rejected() {
    let dir = tmpdir("validate");
    std::fs::write(
        dir.join("nxl.toml"),
        "[package]\nname = \"fixture\"\n\n[[route]]\nmethod = \"POST\"\npath = \"/\"\nhandler = \"handlers/api.nxl\"\nvalidate = [\"name\"]\n",
    )
    .unwrap();
    let error = nxl_compiler::web::Site::load(&dir).unwrap_err();
    assert!(error.message.contains("validate"), "{error}");
    let _ = std::fs::remove_dir_all(&dir);
}

// ── The acceptance: a database-backed NXL API over real HTTP ──────────────────

#[test]
fn a_database_backed_nxl_api_over_real_http() {
    let dir = tmpdir("db_api");
    let project_dir = dir.display().to_string().replace('\\', "/");
    let list = r#"import std.collections;
import std.db;
import std.nuf;

fn handler(request) {
    let handle = std.db.open("PROJECT_DIR");
    let rows = std.db.query(
        handle,
        "SELECT name FROM learners ORDER BY id;"
    );
    std.db.close(handle);
    return std.nuf.json_response(200, { "learners": rows });
}
"#
    .replace("PROJECT_DIR", &project_dir);
    let create = r#"import std.collections;
import std.db;
import std.nuf;

fn handler(request) {
    let input = std.nuf.json_body(request);
    let name = collections.get(input, "name");
    let handle = std.db.open("PROJECT_DIR");
    std.db.script(
        handle,
        "CREATE TABLE IF NOT EXISTS learners (id INTEGER PRIMARY KEY, name TEXT NOT NULL);"
    );
    std.db.execute(handle, "INSERT INTO learners (name) VALUES (?);", name);
    std.db.close(handle);
    return std.nuf.json_response(201, { "name": name });
}
"#
    .replace("PROJECT_DIR", &project_dir);
    std::fs::write(
        dir.join("nxl.toml"),
        "[package]\nname = \"fixture\"\n\n[database]\ndriver = \"sqlite\"\npath = \"database/learners.sqlite\"\n\n[[route]]\nmethod = \"POST\"\npath = \"/api/learners\"\nhandler = \"handlers/create.nxl\"\n\n[[route]]\nmethod = \"GET\"\npath = \"/api/learners\"\nhandler = \"handlers/list.nxl\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("handlers").join("create.nxl"), create).unwrap();
    std::fs::write(dir.join("handlers").join("list.nxl"), list).unwrap();

    // Create two learners over real HTTP.
    for name in ["ada", "grace"] {
        let (head, body) = http_request(
            &dir,
            "POST",
            "/api/learners",
            &[("Content-Type", "application/json")],
            Some(&format!("{{\"name\":\"{name}\"}}")),
        );
        assert_eq!(status_of(&head), 201, "{head}");
        assert_eq!(body, format!("{{\"name\":\"{name}\"}}"));
    }

    // Read them back over real HTTP.
    let (head, body) = http_request(&dir, "GET", "/api/learners", &[], None);
    assert_eq!(status_of(&head), 200, "{head}");
    assert!(body.contains("\"ada\""), "{body}");
    assert!(body.contains("\"grace\""), "{body}");

    // The rows really are in the SQLite file, verified through NDB from Rust.
    let conn = nxl_compiler::ndb::connect(&dir).unwrap();
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM learners;", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 2);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_openapi_description_marks_the_handler_route() {
    let dir = project_with("openapi", "GET", "/api/x", "handlers/x.nxl", LIST);
    let (head, body) = http_request(&dir, "GET", "/openapi.json", &[], None);
    assert_eq!(status_of(&head), 200, "{head}");
    assert!(body.contains("NXL handler handlers/x.nxl"), "{body}");
}

#[test]
fn a_wrong_method_on_a_handler_route_is_method_not_allowed() {
    let dir = project_with(
        "method_405_handler",
        "GET",
        "/api/learners",
        "handlers/list.nxl",
        LIST,
    );
    let (head, _body) = http_request(&dir, "POST", "/api/learners", &[], Some(""));
    assert_eq!(status_of(&head), 405, "{head}");
}

#[test]
fn the_server_binds_and_serves_other_routes_when_a_handler_cannot_compile() {
    // The server must bind even when a handler cannot compile: the route
    // answers at request time with a bare 500 instead, and /openapi.json
    // keeps answering.
    let dir = project_with(
        "degraded",
        "GET",
        "/broken",
        "handlers/broken.nxl",
        "fn handler(request) {\n    this is not valid nxl\n}\n",
    );
    let (head, _body) = http_request(&dir, "GET", "/openapi.json", &[], None);
    assert_eq!(status_of(&head), 200, "{head}");
}
