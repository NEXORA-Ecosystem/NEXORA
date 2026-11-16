//! Programme B, Phase 1, work package P1.5 — NXL database access.
//!
//! The database bridge is VM-only: its tests run on the VM. Each test
//! builds a real SQLite project in a temp directory with the same layout
//! the CLI uses, and runs the actual compiler against it. A capability is
//! only claimed where the corresponding test actually executed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use nxl_compiler::source::SourceFile;

fn tmpdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nxl_p15_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn setup_project(dir: &Path) {
    fs::create_dir_all(dir.join("database")).unwrap();
    fs::write(
        dir.join("nxl.toml"),
        "[package]\nname = \"t\"\n\n[database]\ndriver = \"sqlite\"\npath = \"database/learners.sqlite\"\n",
    )
    .unwrap();
}

fn nxl_path(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

fn vm_output(program: &str) -> Vec<String> {
    let source = SourceFile::new("p15_vm.nxl", program);
    match nxl_compiler::vm::run(&source) {
        Ok(result) => result.output,
        Err(error) => panic!("VM run failed: {error:?}"),
    }
}

fn vm_error(program: &str) -> String {
    let source = SourceFile::new("p15_vm_error.nxl", program);
    match nxl_compiler::vm::run(&source) {
        Ok(result) => panic!("expected a runtime error, got {result:?}"),
        Err(error) => format!("{error:?}"),
    }
}

/// A temp project with the same shape as an NDB application.
struct Project {
    dir: PathBuf,
}

impl Project {
    fn new(tag: &str) -> Self {
        let dir = tmpdir(tag);
        setup_project(&dir);
        Self { dir }
    }

    /// A program that opens the project's database, runs `body`, and closes
    /// the handle. `body` uses the pre-bound `handle`.
    fn program(&self, body: &str) -> String {
        format!(
            "import std.collections;\nimport std.db;\nimport std.strings;\n\
             fn main() {{\n    let handle = std.db.open(\"{}\");\n{}\n    std.db.close(handle);\n}}\n",
            nxl_path(&self.dir),
            body
        )
    }

    fn run(&self, body: &str) -> Vec<String> {
        vm_output(&self.program(body))
    }

    fn run_error(&self, body: &str) -> String {
        vm_error(&self.program(body))
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

const SETUP: &str = "    std.db.script(handle, \"CREATE TABLE IF NOT EXISTS learners (id INTEGER PRIMARY KEY, name TEXT NOT NULL, score INTEGER NOT NULL);\");\n\
                     std.db.execute(handle, \"DELETE FROM learners;\");\n";

// ── The shipped example ───────────────────────────────────────────────────────

#[test]
fn the_shipped_database_example_runs() {
    let bin = env!("CARGO_BIN_EXE_nxlc");
    let tmp = tmpdir("example");
    let examples = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("examples")
        .join("database");
    fs::copy(examples.join("nxl.toml"), tmp.join("nxl.toml")).unwrap();
    copy_dir(&examples.join("src"), &tmp.join("src"));

    let output = Command::new(bin)
        .arg("run")
        .current_dir(&tmp)
        .output()
        .expect("nxlc run must launch");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "stdout={stdout}\nstderr={stderr}");
    assert!(stdout.contains("Map { name: ada, score: 41 }"), "{stdout}");
    assert!(
        stdout.contains("Map { name: grace, score: 67 }"),
        "{stdout}"
    );
    assert!(stdout.contains('2'), "{stdout}");

    let _ = fs::remove_dir_all(&tmp);
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

// ── Open / close ──────────────────────────────────────────────────────────────

#[test]
fn two_open_calls_return_different_handles() {
    let project = Project::new("handles");
    let dir = nxl_path(&project.dir);
    let output = project.run(&format!(
        "    let first = std.db.open(\"{dir}\");
        let second = std.db.open(\"{dir}\");
        print(first != second);
        std.db.close(second);
        std.db.close(first);"
    ));
    assert_eq!(output, ["true"]);
}

#[test]
fn close_reports_whether_the_handle_was_open() {
    let project = Project::new("close");
    let output = project.run(
        "    print(std.db.close(handle));
    print(std.db.close(handle));",
    );
    // The first close removes the handle (true); the second finds it gone
    // (false). The epilogue closes it a third time, silently.
    assert_eq!(output, ["true", "false"]);
}

#[test]
fn an_unconfigured_directory_is_a_catchable_error() {
    let dir = tmpdir("no_manifest"); // no nxl.toml here
    let program = format!(
        "import std.db;\nfn main() {{\n    try {{\n        print(std.db.open(\"{}\"));\n    }} catch error {{\n        print(\"caught\");\n    }}\n}}\n",
        nxl_path(&dir)
    );
    let output = vm_output(&program);
    assert_eq!(output, ["caught"]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_unknown_handle_is_a_catchable_error() {
    let project = Project::new("unknown");
    let output = project.run(
        "    try {
        print(std.db.query(9999, \"SELECT 1;\"));
    } catch error {
        print(\"caught\");
    }",
    );
    assert_eq!(output, ["caught"]);
}

// ── DDL / DML / queries ───────────────────────────────────────────────────────

#[test]
fn create_insert_and_query_round_trip() {
    let project = Project::new("round_trip");
    let output = project.run(
        &format!(
            "{SETUP}    std.db.execute(handle, \"INSERT INTO learners (name, score) VALUES (?, ?);\", \"ada\", 41);
    std.db.execute(handle, \"INSERT INTO learners (name, score) VALUES (?, ?);\", \"grace\", 67);
    let rows = std.db.query(handle, \"SELECT name, score FROM learners ORDER BY id;\");
    print(collections.length(rows));
    print(rows[0]);
    print(rows[1]);"
        ),
    );
    assert_eq!(
        output,
        [
            "2",
            "Map { name: ada, score: 41 }",
            "Map { name: grace, score: 67 }",
        ]
    );
}

#[test]
fn rows_are_maps_with_string_cells() {
    let project = Project::new("cells");
    let output = project.run(
        &format!(
            "{SETUP}    std.db.execute(handle, \"INSERT INTO learners (name, score) VALUES (?, ?);\", \"ada\", 41);
    let rows = std.db.query(handle, \"SELECT score FROM learners;\");
    print(collections.get(rows[0], \"score\"));
    print(strings.parse_int(collections.get(rows[0], \"score\")) == 41);"
        ),
    );
    assert_eq!(output, ["41", "true"]);
}

#[test]
fn null_cells_read_as_the_string_null() {
    let project = Project::new("null");
    let output = project.run(
        &format!(
            "{SETUP}    std.db.script(handle, \"CREATE TABLE IF NOT EXISTS tags (id INTEGER PRIMARY KEY, label TEXT);\");
    std.db.execute(handle, \"INSERT INTO tags (label) VALUES (?);\", std.db.sql_null());
    let rows = std.db.query(handle, \"SELECT label FROM tags;\");
    print(collections.get(rows[0], \"label\"));"
        ),
    );
    assert_eq!(output, ["NULL"]);
}

#[test]
fn bool_params_bind_as_one_and_zero() {
    let project = Project::new("bool");
    let output = project.run(
        &format!(
            "{SETUP}    std.db.script(handle, \"CREATE TABLE IF NOT EXISTS flags (id INTEGER PRIMARY KEY, ok INTEGER NOT NULL);\");
    std.db.execute(handle, \"INSERT INTO flags (ok) VALUES (?);\", true);
    std.db.execute(handle, \"INSERT INTO flags (ok) VALUES (?);\", false);
    let rows = std.db.query(handle, \"SELECT ok FROM flags ORDER BY id;\");
    print(collections.get(rows[0], \"ok\"));
    print(collections.get(rows[1], \"ok\"));"
        ),
    );
    assert_eq!(output, ["1", "0"]);
}

#[test]
fn float_params_bind_as_numbers() {
    let project = Project::new("float");
    let output = project.run(
        &format!(
            "{SETUP}    std.db.script(handle, \"CREATE TABLE IF NOT EXISTS pi (id INTEGER PRIMARY KEY, n FLOAT NOT NULL);\");
    std.db.execute(handle, \"INSERT INTO pi (n) VALUES (?);\", 3.5);
    let rows = std.db.query(handle, \"SELECT n FROM pi;\");
    print(collections.get(rows[0], \"n\"));"
        ),
    );
    assert_eq!(output, ["3.5"]);
}

#[test]
fn execute_reports_the_affected_row_count() {
    let project = Project::new("affected");
    let output = project.run(
        &format!(
            "{SETUP}    print(std.db.execute(handle, \"INSERT INTO learners (name, score) VALUES (?, ?);\", \"ada\", 41));
    print(std.db.execute(handle, \"INSERT INTO learners (name, score) VALUES (?, ?);\", \"grace\", 67));
    print(std.db.execute(handle, \"UPDATE learners SET score = 100 WHERE id = ?;\", 1));"
        ),
    );
    assert_eq!(output, ["1", "1", "1"]);
}

#[test]
fn script_runs_a_multi_statement_script() {
    let project = Project::new("script");
    let output = project.run(
        "    std.db.script(handle, \"CREATE TABLE IF NOT EXISTS a (id INTEGER); CREATE TABLE IF NOT EXISTS b (id INTEGER);\");
    std.db.execute(handle, \"INSERT INTO a VALUES (1);\");
    std.db.execute(handle, \"INSERT INTO b VALUES (2);\");
    let rows = std.db.query(handle, \"SELECT COUNT(*) AS n FROM a;\");
    print(collections.get(rows[0], \"n\"));",
    );
    assert_eq!(output, ["1"]);
}

#[test]
fn query_of_an_empty_table_returns_an_empty_list() {
    let project = Project::new("empty");
    let output = project.run(&format!(
        "{SETUP}    let rows = std.db.query(handle, \"SELECT name FROM learners;\");
    print(collections.length(rows));"
    ));
    assert_eq!(output, ["0"]);
}

#[test]
fn two_projects_keep_independent_handles() {
    let first = Project::new("independent_a");
    let second = Project::new("independent_b");
    let output = first.run(
        &format!(
            "{SETUP}    std.db.execute(handle, \"INSERT INTO learners (name, score) VALUES (?, ?);\", \"ada\", 41);
    let other = std.db.open(\"{}\");
    std.db.script(other, \"CREATE TABLE IF NOT EXISTS learners (id INTEGER PRIMARY KEY, name TEXT NOT NULL, score INTEGER NOT NULL);\");
    let rows = std.db.query(other, \"SELECT COUNT(*) AS n FROM learners;\");
    print(collections.get(rows[0], \"n\"));
    std.db.close(other);",
            nxl_path(&second.dir)
        ),
    );
    assert_eq!(output, ["0"]);
}

#[test]
fn an_unsupported_parameter_value_is_rejected() {
    let project = Project::new("params");
    let output = project.run_error("    print(std.db.query(handle, \"SELECT 1;\", [1]));");
    assert!(
        output.contains("unsupported SQL parameter value"),
        "unexpected error: {output}"
    );
}

// ── VM/JavaScript boundary ────────────────────────────────────────────────────

#[test]
fn db_calls_are_rejected_by_the_javascript_backend() {
    // std::db does blocking I/O against a real engine; Node has no synchronous
    // equivalent, so the JavaScript backend refuses the call at compile time.
    let source = SourceFile::new(
        "db_vm.nxl",
        "import std.db;\nfn main() {\n    print(std.db.open(\".\"));\n}\n",
    );
    let diagnostic = nxl_compiler::backend::compile_js(&source)
        .expect_err("the JavaScript backend must reject std::db");
    assert_eq!(diagnostic.code, "NXL2007");
    assert!(
        diagnostic.message.contains("needs the VM"),
        "{}",
        diagnostic.message
    );
}
