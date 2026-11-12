//! Programme B, Phase 1, work package P1.3 — NXL JSON values.
//!
//! Every test runs the real compiler. VM tests execute bytecode; the
//! JavaScript tests execute the emitted program through Node; the `stdlib`
//! tests call the Rust implementation directly. A capability is only claimed
//! where the corresponding test actually executed.

use nxl_compiler::runtime::{run as js_run, Runtime};
use nxl_compiler::source::SourceFile;
use nxl_compiler::stdlib::{json, NxlValue};

/// Serialises the tests that spawn a `node` process, matching the rest of the
/// suite: a dozen interpreters started at once can exceed the runtime timeout.
static NODE_RUNTIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn vm_output(program: &str) -> Vec<String> {
    let source = SourceFile::new("p13_vm.nxl", program);
    match nxl_compiler::vm::run(&source) {
        Ok(result) => result.output,
        Err(error) => panic!("VM run failed: {error:?}"),
    }
}

fn vm_error(program: &str) -> String {
    let source = SourceFile::new("p13_vm_error.nxl", program);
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
    let source = SourceFile::new("p13_js.nxl", program);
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

fn main() {
    let payload = "{\"name\":\"nexora\",\"version\":1,\"active\":true,\"scores\":[41,67],\"nested\":{\"role\":\"dev\"}}";
    let parsed = std.json.parse(payload);
    print(std.json.stringify(parsed));
    print(std.json.stringify(std.json.parse("[1, 2, 3]")));
    print(std.json.stringify(std.json.parse("null")));

    print(collections.get(parsed, "name"));
    print(collections.length(std.json.parse("[1, 2, 3]")));

    for key in parsed {
        print(key);
    }
}
"#;

const DEMO_EXPECTED: [&str; 10] = [
    "{\"name\":\"nexora\",\"version\":1,\"active\":true,\"scores\":[41,67],\"nested\":{\"role\":\"dev\"}}",
    "[1,2,3]",
    "null",
    "nexora",
    "3",
    "name",
    "version",
    "active",
    "scores",
    "nested",
];

// ── The required demonstration ────────────────────────────────────────────────

#[test]
fn json_demo_produces_the_expected_output() {
    assert_eq!(vm_output(DEMO), DEMO_EXPECTED);
}

#[test]
fn the_shipped_json_example_runs() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/json/src/main.nxl");
    let program = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    assert_eq!(vm_output(&program), DEMO_EXPECTED);
}

// ── Serialization ─────────────────────────────────────────────────────────────

#[test]
fn stringify_escapes_quotes_backslashes_and_control() {
    let output = vm_output(
        r#"
import std.json;
fn main() {
    print(std.json.stringify("a\"b\\c\nd\te\rf"));
    let control = std.json.parse("\"a\\u0008b\\u000cc\\u001f\"");
    print(std.json.stringify(control));
}
"#,
    );
    assert_eq!(output, [r#""a\"b\\c\nd\te\rf""#, r#""a\bb\fc\u001f""#]);
}

#[test]
fn stringify_preserves_insertion_order() {
    let output = vm_output(
        r#"
import std.json;
fn main() {
    let value = { "z": 1, "a": 2, "m": 3 };
    print(std.json.stringify(value));
}
"#,
    );
    assert_eq!(output, [r#"{"z":1,"a":2,"m":3}"#]);
}

#[test]
fn stringify_of_nan_and_infinity_is_null() {
    let output = vm_output(
        r#"
import std.json;
fn main() {
    let infinity = 1.0 / 0.0;
    print(std.json.stringify(infinity));
    print(std.json.stringify(0.0 * infinity));
}
"#,
    );
    assert_eq!(output, ["null", "null"]);
}

#[test]
fn stringify_of_a_list_uses_compact_json() {
    let output = vm_output(
        r#"
import std.json;
fn main() {
    print(std.json.stringify([1, 2, 3]));
    print(std.json.stringify(["a", "b"]));
    print(std.json.stringify([]));
}
"#,
    );
    assert_eq!(output, ["[1,2,3]", "[\"a\",\"b\"]", "[]"]);
}

// ── Parsing ───────────────────────────────────────────────────────────────────

#[test]
fn parse_round_trips_a_nested_value() {
    let input = r#"{"name":"nexora","items":[1,2,{"flag":true},null]}"#;
    let parsed = json::parse(input).expect("the fixture parses");
    assert_eq!(json::stringify(&parsed), input);
}

#[test]
fn parse_converts_a_string_with_surrogate_pairs_and_multibyte_characters() {
    let value = json::parse(r#"{"text":"\uD83D\uDE00 é"}"#).expect("UTF-16 surrogate pair parses");
    let NxlValue::Map(pairs) = value else {
        panic!("expected a map");
    };
    let NxlValue::Str(text) = &pairs[0].1 else {
        panic!("expected a string");
    };
    assert!(
        text.ends_with("😀 é"),
        "expected the decoded characters, got {text}"
    );
}

#[test]
fn parse_rejects_an_escaped_lone_surrogate() {
    assert!(json::parse(r#"{"text":"\uD83D"}"#).is_err());
}

#[test]
fn parse_handles_multibyte_strings_without_crashing() {
    // A multi-byte character used to advance the parser by one byte instead of
    // its UTF-8 length, which panicked on the next byte.
    let value = json::parse(r#"{"text":"é"}"#).expect("multi-byte strings parse");
    assert_eq!(
        value,
        NxlValue::Map(vec![("text".to_owned(), NxlValue::Str("é".to_owned()))])
    );
}

#[test]
fn parse_rejects_invalid_json() {
    assert!(json::parse("{bad}").is_err());
    assert!(json::parse("").is_err());
    assert!(json::parse("nul").is_err());
    assert!(json::parse("{\"a\"}").is_err());
}

#[test]
fn parse_rejects_trailing_data() {
    assert!(json::parse("{} {}").is_err());
    assert!(json::parse("1 2").is_err());
}

#[test]
fn parsed_json_distinguishes_int_and_float() {
    let output = vm_output(
        r#"
import std.json;
fn main() {
    print(std.json.parse("1") == 1);
    print(std.json.parse("1.0") == 1);
}
"#,
    );
    assert_eq!(output, ["true", "false"]);
}

#[test]
fn missing_key_in_json_lookup_is_a_catchable_error() {
    let output = vm_output(
        r#"
import std.collections;
import std.json;
fn main() {
    try {
        print(collections.get(std.json.parse("{\"a\":1}"), "b"));
    } catch error {
        print(error);
    }
}
"#,
    );
    assert_eq!(output, ["key 'b' not found in map"]);
}

#[test]
fn parsed_json_is_a_map_for_the_map_operators() {
    let output = vm_output(
        r#"
import std.collections;
import std.json;
fn main() {
    let value = std.json.parse("{\"a\":1,\"b\":2}");
    print(collections.contains_key(value, "a"));
    print(collections.keys(value));
    print(collections.values(value));
}
"#,
    );
    assert_eq!(output, ["true", "[a, b]", "[1, 2]"]);
}

#[test]
fn parsed_json_prints_like_a_map() {
    let output = vm_output(
        r#"
import std.json;
fn main() {
    print(std.json.parse("{\"a\":1}"));
}
"#,
    );
    assert_eq!(output, ["Map { a: 1 }"]);
}

#[test]
fn nested_null_and_bool_survive_a_round_trip() {
    let output = vm_output(
        r#"
import std.json;
fn main() {
    let value = std.json.parse("{\"flag\":false,\"missing\":null,\"nested\":{\"on\":true}}");
    print(std.json.stringify(value));
}
"#,
    );
    assert_eq!(
        output,
        [r#"{"flag":false,"missing":null,"nested":{"on":true}}"#]
    );
}

// ── Error behaviour ───────────────────────────────────────────────────────────

#[test]
fn a_non_string_argument_to_parse_is_rejected() {
    let messages = vm_error(
        r#"
import std.json;
fn main() {
    print(std.json.parse(1));
}
"#,
    );
    assert!(
        messages.contains("argument 1 has the wrong type"),
        "unexpected error: {messages}"
    );
}

#[test]
fn invalid_json_is_a_catchable_error() {
    let output = vm_output(
        r#"
import std.json;
fn main() {
    try {
        print(std.json.parse("{bad"));
    } catch error {
        print("caught");
    }
}
"#,
    );
    assert_eq!(output, ["caught"]);
}

#[test]
fn empty_json_values_round_trip() {
    let output = vm_output(
        r#"
import std.json;
fn main() {
    print(std.json.stringify(std.json.parse("{}")));
    print(std.json.stringify(std.json.parse("[]")));
}
"#,
    );
    assert_eq!(output, ["{}", "[]"]);
}

// ── Type rules ────────────────────────────────────────────────────────────────

#[test]
fn json_values_flow_into_annotated_map_and_list_bindings() {
    let accepted = SourceFile::new(
        "p13_json_type_ok.nxl",
        r#"
import std.json;
fn main() {
    let value = std.json.parse("{\"a\":1}");
    let scores: Map<String, Int> = value;
    let items: [Int] = std.json.parse("[1, 2]");
    let text: String = std.json.stringify(scores) + std.json.stringify(items);
    print(text);
}
"#,
    );
    nxl_compiler::compile_to_nir(&accepted).expect("JSON values flow into annotated bindings");
}

// ── VM / JavaScript parity ────────────────────────────────────────────────────

#[test]
fn vm_and_javascript_agree_on_the_demo() {
    let vm = vm_output(DEMO).join("\n");
    let js = js_stdout(DEMO);
    assert_eq!(vm, js, "the two backends must produce the same output");
}

#[test]
fn vm_and_javascript_agree_on_nested_json() {
    let program = r#"
import std.json;
fn main() {
    let value = std.json.parse("{\"a\":[1,{\"b\":null}],\"c\":true}");
    print(std.json.stringify(value));
}
"#;
    assert_eq!(vm_output(program).join("\n"), js_stdout(program));
}

#[test]
fn vm_and_javascript_agree_on_the_error_paths() {
    let program = r#"
import std.json;
fn main() {
    try {
        print(std.json.parse("{bad"));
    } catch error {
        print("caught");
    }
}
"#;
    assert_eq!(vm_output(program).join("\n"), js_stdout(program));
}
