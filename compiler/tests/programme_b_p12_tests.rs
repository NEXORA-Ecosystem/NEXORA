//! Programme B, Phase 1, work package P1.2 — NXL maps.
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
    let source = SourceFile::new("p12_vm.nxl", program);
    match nxl_compiler::vm::run(&source) {
        Ok(result) => result.output,
        Err(error) => panic!("VM run failed: {error:?}"),
    }
}

fn vm_error(program: &str) -> String {
    let source = SourceFile::new("p12_vm_error.nxl", program);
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
    let source = SourceFile::new("p12_js.nxl", program);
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

fn main() {
    let scores = { "ada": 41, "grace": 67, "alan": 55 };
    print(collections.length(scores));
    print(collections.get(scores, "grace"));
    print(collections.contains_key(scores, "ada"));

    let all_scores = collections.insert(scores, "edsger", 90);
    print(collections.length(all_scores));
    print(collections.length(scores));

    print(collections.get_or(all_scores, "edsger", 0));

    for name in all_scores {
        print(name);
    }

    print(collections.keys(all_scores));
    print(collections.values(all_scores));
}
"#;

const DEMO_EXPECTED: [&str; 12] = [
    "3",
    "67",
    "true",
    "4",
    "3",
    "90",
    "ada",
    "grace",
    "alan",
    "edsger",
    "[ada, grace, alan, edsger]",
    "[41, 67, 55, 90]",
];

// ── The required demonstration ────────────────────────────────────────────────

#[test]
fn map_demo_produces_the_expected_output() {
    assert_eq!(vm_output(DEMO), DEMO_EXPECTED);
}

#[test]
fn the_shipped_map_example_runs() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/maps/src/main.nxl");
    let program = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    assert_eq!(vm_output(&program), DEMO_EXPECTED);
}

// ── Individual operations ─────────────────────────────────────────────────────

#[test]
fn empty_and_literal_maps_report_their_size() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    print(collections.length({}));
    print(collections.is_empty({}));
    print(collections.length({ "a": 1, "b": 2 }));
    print(collections.is_empty(collections.empty_map()));
}
"#,
    );
    assert_eq!(output, ["0", "true", "2", "true"]);
}

#[test]
fn get_get_or_contains_key_and_remove() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let scores = { "ada": 41, "grace": 67 };
    print(collections.get(scores, "ada"));
    print(collections.get_or(scores, "alan", 55));
    print(collections.contains_key(scores, "grace"));
    print(collections.contains_key(scores, "alan"));

    let trimmed = collections.remove(scores, "ada");
    print(collections.length(trimmed));
    print(collections.length(scores));
}
"#,
    );
    assert_eq!(output, ["41", "55", "true", "false", "1", "2"]);
}

#[test]
fn insert_adds_or_replaces_in_place() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let scores = { "ada": 41, "grace": 67 };
    let replaced = collections.insert(scores, "ada", 100);
    print(collections.keys(replaced));
    print(collections.values(replaced));
    print(collections.length(replaced));
    print(collections.get(scores, "ada"));
}
"#,
    );
    assert_eq!(output, ["[ada, grace]", "[100, 67]", "2", "41",]);
}

#[test]
fn removing_a_missing_key_is_a_no_op() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let scores = { "ada": 41 };
    let same = collections.remove(scores, "alan");
    print(collections.length(same));
    print(collections.get(same, "ada"));
}
"#,
    );
    assert_eq!(output, ["1", "41"]);
}

#[test]
fn for_in_a_map_yields_its_keys() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let scores = { "ada": 41, "grace": 67 };
    for name in scores {
        print(name);
    }
}
"#,
    );
    assert_eq!(output, ["ada", "grace"]);
}

#[test]
fn map_equality_is_order_independent() {
    let output = vm_output(
        r#"
fn main() {
    let left = { "a": 1, "b": 2 };
    let right = { "b": 2, "a": 1 };
    print(left == right);
    print(left != right);
    print(left == { "a": 1 });
}
"#,
    );
    assert_eq!(output, ["true", "false", "false"]);
}

#[test]
fn nested_maps_are_maps_all_the_way_down() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let config = { "limits": { "max": 10 } };
    print(collections.get(collections.get(config, "limits"), "max"));
    print(collections.length(collections.get(config, "limits")));
}
"#,
    );
    assert_eq!(output, ["10", "1"]);
}

// ── Error behaviour ───────────────────────────────────────────────────────────

#[test]
fn a_missing_key_is_a_catchable_error() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    try {
        print(collections.get({ "a": 1 }, "b"));
    } catch error {
        print(error);
    }
}
"#,
    );
    assert_eq!(output, ["key 'b' not found in map"]);
}

#[test]
fn get_or_never_raises_for_a_missing_key() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let value = collections.get_or({ "a": 1 }, "missing", 0);
    print(value);
}
"#,
    );
    assert_eq!(output, ["0"]);
}

#[test]
fn a_non_string_key_is_a_type_error() {
    let source = SourceFile::new(
        "p12_key_type.nxl",
        r#"
fn main() {
    let scores = { 1: "ada" };
    print(scores);
}
"#,
    );
    let error = nxl_compiler::compile_to_nir(&source).expect_err("an Int cannot be a map key");
    assert!(
        error.message.contains("map keys must be strings"),
        "unexpected diagnostic: {error:?}"
    );
}

#[test]
fn a_duplicate_literal_key_is_a_type_error() {
    let source = SourceFile::new(
        "p12_duplicate_key.nxl",
        r#"
fn main() {
    let scores = { "ada": 41, "ada": 67 };
    print(scores);
}
"#,
    );
    let error =
        nxl_compiler::compile_to_nir(&source).expect_err("a literal key may only appear once");
    assert!(
        error.message.contains("duplicate map key"),
        "unexpected diagnostic: {error:?}"
    );
}

#[test]
fn a_mixed_value_literal_is_a_type_error() {
    let source = SourceFile::new(
        "p12_mixed_values.nxl",
        r#"
fn main() {
    let scores = { "ada": 41, "grace": "sixty-seven" };
    print(scores);
}
"#,
    );
    let error = nxl_compiler::compile_to_nir(&source).expect_err("a map literal is homogeneous");
    assert!(
        error.message.contains("cannot mix"),
        "unexpected diagnostic: {error:?}"
    );
}

#[test]
fn insert_rejects_an_incompatible_value_type() {
    let source = SourceFile::new(
        "p12_insert_type.nxl",
        r#"
import std.collections;
fn main() {
    let scores = { "ada": 41 };
    print(collections.insert(scores, "grace", "sixty-seven"));
}
"#,
    );
    let error = nxl_compiler::compile_to_nir(&source)
        .expect_err("a String cannot join a map of Int values");
    assert!(
        error.message.contains("cannot mix"),
        "unexpected diagnostic: {error:?}"
    );
}

#[test]
fn a_non_string_lookup_key_is_a_type_error() {
    let source = SourceFile::new(
        "p12_lookup_key_type.nxl",
        r#"
import std.collections;
fn main() {
    let scores = { "ada": 41 };
    print(collections.get(scores, 1));
}
"#,
    );
    let error = nxl_compiler::compile_to_nir(&source).expect_err("a lookup key must be a String");
    assert!(
        error.message.contains("String map key"),
        "unexpected diagnostic: {error:?}"
    );
}

#[test]
fn a_non_map_argument_is_rejected_with_a_clear_message() {
    let messages = vm_error(
        r#"
import std.collections;
fn main() {
    print(collections.get([1, 2], "a"));
}
"#,
    );
    assert!(
        messages.contains("expected a map"),
        "unexpected error: {messages}"
    );
}

// ── Type rules ────────────────────────────────────────────────────────────────

#[test]
fn map_types_are_preserved_and_checked() {
    let accepted = SourceFile::new(
        "p12_map_type_ok.nxl",
        r#"
import std.collections;
fn main() {
    let scores: Map<String, Int> = { "ada": 41 };
    let value: Int = collections.get(scores, "ada");
    let grown: Map<String, Int> = collections.insert(scores, "grace", 67);
    let keys: [String] = collections.keys(scores);
    let values: [Int] = collections.values(scores);
    print(value + collections.length(grown) + collections.length(keys) + collections.length(values));
}
"#,
    );
    nxl_compiler::compile_to_nir(&accepted).expect("the map type is preserved");

    let rejected = SourceFile::new(
        "p12_map_type_bad.nxl",
        r#"
import std.collections;
fn main() {
    let scores = { "ada": 41 };
    let wrong: Map<String, String> = scores;
    print(wrong);
}
"#,
    );
    nxl_compiler::compile_to_nir(&rejected)
        .expect_err("a Map<String, Int> is not a Map<String, String>");
}

#[test]
fn get_returns_the_map_value_type() {
    let accepted = SourceFile::new(
        "p12_get_type_ok.nxl",
        r#"
import std.collections;
fn main() {
    let scores = { "ada": 41 };
    let value: Int = collections.get(scores, "ada");
    print(value);
}
"#,
    );
    nxl_compiler::compile_to_nir(&accepted).expect("get yields the map's value type");

    let rejected = SourceFile::new(
        "p12_get_type_bad.nxl",
        r#"
import std.collections;
fn main() {
    let scores = { "ada": 41 };
    let value: String = collections.get(scores, "ada");
    print(value);
}
"#,
    );
    nxl_compiler::compile_to_nir(&rejected)
        .expect_err("get cannot turn an Int value into a String");
}

#[test]
fn the_empty_map_is_assignable_to_any_map_type() {
    let accepted = SourceFile::new(
        "p12_empty_map_type_ok.nxl",
        r#"
import std.collections;
fn main() {
    let scores: Map<String, Int> = collections.empty_map();
    print(collections.length(scores));
}
"#,
    );
    nxl_compiler::compile_to_nir(&accepted).expect("the empty map is a map wildcard");
}

// ── VM / JavaScript parity ────────────────────────────────────────────────────

#[test]
fn vm_and_javascript_agree_on_the_demo() {
    let vm = vm_output(DEMO).join("\n");
    let js = js_stdout(DEMO);
    assert_eq!(vm, js, "the two backends must produce the same output");
}

#[test]
fn vm_and_javascript_agree_on_map_equality_and_iteration() {
    let program = r#"
import std.collections;
fn main() {
    let left = { "a": 1, "b": 2 };
    let right = { "b": 2, "a": 1 };
    print(left == right);
    for name in right {
        print(name);
    }
    print(collections.keys(left));
}
"#;
    assert_eq!(vm_output(program).join("\n"), js_stdout(program));
}

#[test]
fn vm_and_javascript_agree_on_the_error_paths() {
    let program = r#"
import std.collections;
fn main() {
    try {
        print(collections.get({ "a": 1 }, "b"));
    } catch error {
        print(error);
    }
}
"#;
    assert_eq!(vm_output(program).join("\n"), js_stdout(program));
}
