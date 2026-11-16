//! Programme B, Phase 1, work package P1.4 — NXL request/response values.
//!
//! Every test runs the real compiler. VM tests execute bytecode; the
//! JavaScript tests execute the emitted program through Node. A capability is
//! only claimed where the corresponding test actually executed.

use nxl_compiler::runtime::{run as js_run, Runtime};
use nxl_compiler::source::SourceFile;

/// Serialises the tests that spawn a `node` process, matching the rest of the
/// suite: a dozen interpreters started at once can exceed the runtime timeout.
static NODE_RUNTIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn vm_output(program: &str) -> Vec<String> {
    let source = SourceFile::new("p14_vm.nxl", program);
    match nxl_compiler::vm::run(&source) {
        Ok(result) => result.output,
        Err(error) => panic!("VM run failed: {error:?}"),
    }
}

fn vm_error(program: &str) -> String {
    let source = SourceFile::new("p14_vm_error.nxl", program);
    match nxl_compiler::vm::run(&source) {
        Ok(result) => panic!("expected a runtime error, got {result:?}"),
        Err(error) => format!("{error:?}"),
    }
}

fn js_stdout(program: &str) -> String {
    let _guard = NODE_RUNTIME
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if !Runtime::node_available() {
        panic!("node is required for the JavaScript parity tests");
    }
    let source = SourceFile::new("p14_js.nxl", program);
    let result = js_run(&source).expect("the program should emit JavaScript");
    assert!(
        result.success(),
        "JavaScript run exited {}: stdout={:?} stderr={:?}",
        result.exit_code,
        result.stdout,
        result.stderr
    );
    result.stdout.trim_end().to_owned()
}

const DEMO: &str = r#"
import std.collections;
import std.json;
import std.nuf;

fn main() {
    let posted = "{\"name\":\"ada\"}";
    let with_body = std.nuf.with_body(std.nuf.request("POST", "/learners"), posted);
    let request = std.nuf.with_query(with_body, "include", "scores");
    print(std.nuf.query(request, "include"));

    let payload = std.nuf.json_body(request);
    let raw_response = std.nuf.json_response(201, payload);
    let response = std.nuf.with_header(raw_response, "X-Powered-By", "nexora");
    print(collections.get(response, "status"));
    print(collections.get(response, "body"));
    print(std.nuf.header(response, "content-type"));
    print(std.nuf.header(response, "X-POWERED-BY"));

    try {
        std.nuf.header(response, "location");
        print("no error");
    } catch error {
        print("caught");
    }
}
"#;

const DEMO_EXPECTED: [&str; 6] = [
    "scores",
    "201",
    "{\"name\":\"ada\"}",
    "application/json; charset=utf-8",
    "nexora",
    "caught",
];

// ── The required demonstration ────────────────────────────────────────────────

#[test]
fn nuf_demo_produces_the_expected_output() {
    assert_eq!(vm_output(DEMO), DEMO_EXPECTED);
}

#[test]
fn the_shipped_http_response_example_runs() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/http_response/src/main.nxl");
    let program = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    assert_eq!(vm_output(&program), DEMO_EXPECTED);
}

// ── Request construction ──────────────────────────────────────────────────────

#[test]
fn a_request_has_the_expected_shape() {
    let output = vm_output(
        r#"
import std.collections;
import std.nuf;
fn main() {
    let request = std.nuf.request("POST", "/learners");
    print(collections.get(request, "method"));
    print(collections.get(request, "path"));
    print(collections.keys(request));
}
"#,
    );
    assert_eq!(
        output,
        [
            "POST",
            "/learners",
            "[method, path, query, headers, cookies, body]"
        ]
    );
}

#[test]
fn with_body_with_query_and_with_cookie_build_new_values() {
    let output = vm_output(
        r#"
import std.collections;
import std.nuf;
fn main() {
    let base = std.nuf.request("GET", "/");
    let query = std.nuf.with_query(base, "q", "one");
    print(collections.get(query, "query"));
    let cookie = std.nuf.with_cookie(base, "theme", "dark");
    print(collections.get(cookie, "cookies"));
    let bodied = std.nuf.with_body(base, "payload");
    print(collections.get(bodied, "body"));
    print(collections.get(base, "body"));
}
"#,
    );
    assert_eq!(
        output,
        ["Map { q: one }", "Map { theme: dark }", "payload", ""]
    );
}

#[test]
fn with_query_replaces_an_existing_parameter() {
    let output = vm_output(
        r#"
import std.collections;
import std.nuf;
fn main() {
    let one = std.nuf.with_query(std.nuf.request("GET", "/"), "q", "one");
    let two = std.nuf.with_query(one, "q", "two");
    print(collections.length(collections.get(two, "query")));
    print(std.nuf.query(two, "q"));
}
"#,
    );
    assert_eq!(output, ["1", "two"]);
}

#[test]
fn with_header_replaces_an_existing_header_case_insensitively() {
    let output = vm_output(
        r#"
import std.collections;
import std.nuf;
fn main() {
    let first = std.nuf.with_header(std.nuf.request("GET", "/"), "X-Trace-Id", "a");
    let second = std.nuf.with_header(first, "x-trace-id", "b");
    print(std.nuf.header(second, "X-TRACE-ID"));
    print(collections.length(collections.get(second, "headers")));
}
"#,
    );
    assert_eq!(output, ["b", "1"]);
}

// ── Response construction ─────────────────────────────────────────────────────

#[test]
fn a_text_response_sets_status_and_a_text_plain_content_type() {
    let output = vm_output(
        r#"
import std.collections;
import std.nuf;
fn main() {
    let response = std.nuf.response(200, "ok");
    print(collections.get(response, "status"));
    print(collections.get(response, "body"));
    print(std.nuf.header(response, "content-type"));
}
"#,
    );
    assert_eq!(output, ["200", "ok", "text/plain; charset=utf-8"]);
}

#[test]
fn a_json_response_serialises_the_value_and_sets_a_json_content_type() {
    let output = vm_output(
        r#"
import std.collections;
import std.json;
import std.nuf;
fn main() {
    let body = std.json.parse("{\"a\":1,\"b\":[1,2]}");
    let response = std.nuf.json_response(201, body);
    print(collections.get(response, "status"));
    print(collections.get(response, "body"));
    print(std.nuf.header(response, "content-type"));
}
"#,
    );
    assert_eq!(
        output,
        [
            "201",
            "{\"a\":1,\"b\":[1,2]}",
            "application/json; charset=utf-8",
        ]
    );
}

#[test]
fn an_error_response_carries_a_json_error_body() {
    let output = vm_output(
        r#"
import std.collections;
import std.nuf;
fn main() {
    let response = std.nuf.error_response(422, "missing field");
    print(collections.get(response, "status"));
    print(collections.get(response, "body"));
}
"#,
    );
    assert_eq!(output, ["422", "{\"error\":\"missing field\"}"]);
}

#[test]
fn a_redirect_response_is_302_with_a_location_header() {
    let output = vm_output(
        r#"
import std.collections;
import std.nuf;
fn main() {
    let response = std.nuf.redirect("/learners/ada");
    print(collections.get(response, "status"));
    print(std.nuf.header(response, "location"));
}
"#,
    );
    assert_eq!(output, ["302", "/learners/ada"]);
}

// ── Header and body readers ───────────────────────────────────────────────────

#[test]
fn header_lookups_are_case_insensitive() {
    let output = vm_output(
        r#"
import std.nuf;
fn main() {
    let response = std.nuf.json_response(200, 1);
    print(std.nuf.header(response, "CONTENT-TYPE"));
    print(std.nuf.header(response, "content-TYPE"));
}
"#,
    );
    assert_eq!(
        output,
        [
            "application/json; charset=utf-8",
            "application/json; charset=utf-8"
        ]
    );
}

#[test]
fn a_missing_header_is_a_catchable_error() {
    let output = vm_output(
        r#"
import std.nuf;
fn main() {
    try {
        print(std.nuf.header(std.nuf.request("GET", "/"), "x-missing"));
    } catch error {
        print(error);
    }
}
"#,
    );
    assert_eq!(output, ["header 'x-missing' not present"]);
}

#[test]
fn a_missing_query_parameter_is_a_catchable_error() {
    let output = vm_output(
        r#"
import std.nuf;
fn main() {
    try {
        print(std.nuf.query(std.nuf.request("GET", "/"), "q"));
    } catch error {
        print(error);
    }
}
"#,
    );
    assert_eq!(output, ["query parameter 'q' not present"]);
}

#[test]
fn a_missing_cookie_is_a_catchable_error() {
    let output = vm_output(
        r#"
import std.nuf;
fn main() {
    try {
        print(std.nuf.cookie(std.nuf.request("GET", "/"), "session"));
    } catch error {
        print(error);
    }
}
"#,
    );
    assert_eq!(output, ["cookie 'session' not present"]);
}

#[test]
fn json_body_parses_an_invalid_body_as_a_catchable_error() {
    let output = vm_output(
        r#"
import std.nuf;
fn main() {
    try {
        let request = std.nuf.with_body(std.nuf.request("POST", "/"), "{bad");
        print(std.nuf.json_body(request));
    } catch error {
        print("caught");
    }
}
"#,
    );
    assert_eq!(output, ["caught"]);
}

#[test]
fn json_body_round_trips_a_posted_document() {
    let output = vm_output(
        r#"
import std.collections;
import std.json;
import std.nuf;
fn main() {
    let request = std.nuf.with_body(std.nuf.request("POST", "/"), "{\"name\":\"ada\",\"n\":1}");
    let body = std.nuf.json_body(request);
    print(collections.get(body, "name"));
    print(collections.get(body, "n"));
}
"#,
    );
    assert_eq!(output, ["ada", "1"]);
}

#[test]
fn a_non_map_argument_is_rejected_with_a_clear_message() {
    let messages = vm_error(
        r#"
import std.nuf;
fn main() {
    print(std.nuf.header(5, "content-type"));
}
"#,
    );
    assert!(
        messages.contains("expected a"),
        "unexpected error: {messages}"
    );
}

#[test]
fn a_non_integer_status_is_rejected() {
    let messages = vm_error(
        r#"
import std.nuf;
fn main() {
    print(std.nuf.response("201", "body"));
}
"#,
    );
    assert!(
        messages.contains("argument 1 has the wrong type"),
        "unexpected error: {messages}"
    );
}

// ── Map interoperability ──────────────────────────────────────────────────────

#[test]
fn nuf_values_are_ordinary_maps() {
    let output = vm_output(
        r#"
import std.collections;
import std.nuf;
fn main() {
    let response = std.nuf.json_response(200, 1);
    print(collections.length(response));
    print(collections.keys(response));
    print(collections.get(response, "status"));
    print(collections.is_empty(collections.get(response, "headers")));
}
"#,
    );
    assert_eq!(output, ["3", "[status, body, headers]", "200", "false"]);
}

#[test]
fn nuf_values_flow_into_annotated_map_bindings() {
    let accepted = SourceFile::new(
        "p14_nuf_type_ok.nxl",
        r#"
import std.collections;
import std.nuf;
fn main() {
    let response = std.nuf.response(201, "body");
    let status: Int = collections.get(response, "status");
    print(status);
}
"#,
    );
    nxl_compiler::compile_to_nir(&accepted).expect("NUF values flow into annotated bindings");
}

// ── VM / JavaScript parity ────────────────────────────────────────────────────

#[test]
fn vm_and_javascript_agree_on_the_demo() {
    let vm = vm_output(DEMO).join("\n");
    let js = js_stdout(DEMO);
    assert_eq!(vm, js, "the two backends must produce the same output");
}

#[test]
fn vm_and_javascript_agree_on_response_construction() {
    let program = r#"
import std.json;
import std.nuf;
fn main() {
    let response = std.nuf.redirect("/learners");
    print(std.nuf.header(response, "location"));
    print(std.nuf.header(response, "CONTENT-TYPE"));
    print(std.json.stringify(std.nuf.error_response(404, "missing")));
}
"#;
    assert_eq!(vm_output(program).join("\n"), js_stdout(program));
}

#[test]
fn vm_and_javascript_agree_on_the_error_paths() {
    let program = r#"
import std.nuf;
fn main() {
    try {
        print(std.nuf.header(std.nuf.request("GET", "/"), "x-missing"));
    } catch error {
        print("caught");
    }
}
"#;
    assert_eq!(vm_output(program).join("\n"), js_stdout(program));
}
