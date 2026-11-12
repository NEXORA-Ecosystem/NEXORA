//! Programme B, Phase 1, work package P1.1 — NXL collection operations.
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
    let source = SourceFile::new("p11_vm.nxl", program);
    match nxl_compiler::vm::run(&source) {
        Ok(result) => result.output,
        Err(error) => panic!("VM run failed: {error:?}"),
    }
}

fn vm_error(program: &str) -> String {
    let source = SourceFile::new("p11_vm_error.nxl", program);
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
    let source = SourceFile::new("p11_js.nxl", program);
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
    let double = fn(score: Int) -> Int { return score * 2 };
    let passing = fn(score: Int) -> Bool { return score >= 50 };

    let scores = [41, 67, 55];
    print(collections.length(scores));
    print(collections.contains(scores, 67));

    let all_scores = collections.append(scores, 90);
    print(collections.length(all_scores));
    print(collections.contains(all_scores, 100));

    let passes = collections.filter(all_scores, passing);
    print(collections.join(passes, ", "));

    let doubled = collections.map(passes, double);
    print(collections.join(doubled, ", "));

    let mut total = 0;
    for score in doubled {
        total = total + score;
    }
    print(total);

    print(collections.is_empty([]));
    print(collections.reverse(doubled)[0]);
}
"#;

const DEMO_EXPECTED: [&str; 9] = [
    "3",
    "true",
    "4",
    "false",
    "67, 55, 90",
    "134, 110, 180",
    "424",
    "true",
    "180",
];

// ── The required demonstration ────────────────────────────────────────────────

#[test]
fn collection_demo_produces_the_expected_output() {
    assert_eq!(vm_output(DEMO), DEMO_EXPECTED);
}

#[test]
fn the_shipped_collection_example_runs() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/collections/src/main.nxl");
    let program = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    assert_eq!(vm_output(&program), DEMO_EXPECTED);
}

// ── Individual operations ─────────────────────────────────────────────────────

#[test]
fn length_contains_and_is_empty() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    print(collections.length([10, 20, 30]));
    print(collections.length([]));
    print(collections.is_empty([]));
    print(collections.is_empty([1]));
    print(collections.contains([10, 20, 30], 20));
    print(collections.contains([10, 20, 30], 99));
}
"#,
    );
    assert_eq!(output, ["3", "0", "true", "false", "true", "false"]);
}

#[test]
fn append_and_concat_return_new_lists() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let original = [1, 2];
    let grown = collections.append(original, 3);
    print(collections.length(original));
    print(collections.length(grown));
    print(collections.join(grown, ","));

    let joined = collections.concat([1, 2], [3, 4]);
    print(collections.join(joined, ","));
    print(collections.length(joined));
}
"#,
    );
    assert_eq!(output, ["2", "3", "1,2,3", "1,2,3,4", "4"]);
}

#[test]
fn map_and_filter_call_the_supplied_closures() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let square = fn(n: Int) -> Int { return n * n };
    let even = fn(n: Int) -> Bool { return n % 2 == 0 };
    print(collections.join(collections.map([1, 2, 3], square), ","));
    print(collections.join(collections.filter([1, 2, 3, 4], even), ","));
}
"#,
    );
    assert_eq!(output, ["1,4,9", "2,4"]);
}

#[test]
fn map_and_filter_handle_empty_and_single_element_lists() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let double = fn(n: Int) -> Int { return n * 2 };
    let accept = fn(n: Int) -> Bool { return n > 0 };
    print(collections.length(collections.map([], double)));
    print(collections.length(collections.filter([], accept)));
    print(collections.join(collections.map([7], double), ","));
    print(collections.join(collections.filter([7], accept), ","));
}
"#,
    );
    assert_eq!(output, ["0", "0", "14", "7"]);
}

#[test]
fn contains_compares_nested_lists_structurally() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let rows = [[1, 2], [3, 4]];
    print(collections.contains(rows, [3, 4]));
    print(collections.contains(rows, [4, 3]));
}
"#,
    );
    assert_eq!(output, ["true", "false"]);
}

#[test]
fn join_and_reverse_preserve_order() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    print(collections.join([3, 1, 2], "-"));
    print(collections.join(collections.reverse([3, 1, 2]), "-"));
    print(collections.join(collections.reverse([]), "-"));
}
"#,
    );
    assert_eq!(output, ["3-1-2", "2-1-3", ""]);
}

// ── Error behaviour ───────────────────────────────────────────────────────────

#[test]
fn an_out_of_bounds_index_is_a_catchable_error() {
    let output = vm_output(
        r#"
fn main() {
    let scores = [1, 2];
    try {
        print(scores[5]);
    } catch error {
        print("out of bounds");
    }
}
"#,
    );
    assert_eq!(output, ["out of bounds"]);
}

#[test]
fn filter_rejects_a_callback_that_does_not_return_bool() {
    let output = vm_output(
        r#"
import std.collections;
fn main() {
    let not_bool = fn(n: Int) -> Int { return n };
    try {
        let result = collections.filter([1, 2], not_bool);
        print(result);
    } catch error {
        print("filter rejected");
    }
}
"#,
    );
    assert_eq!(output, ["filter rejected"]);
}

#[test]
fn map_rejects_a_non_function_argument() {
    let messages = vm_error(
        r#"
import std.collections;
fn main() {
    print(collections.map([1, 2], 5));
}
"#,
    );
    assert!(
        messages.contains("expects a function"),
        "unexpected error: {messages}"
    );
}

#[test]
fn a_non_list_argument_is_rejected_with_a_clear_message() {
    let messages = vm_error(
        r#"
import std.collections;
fn main() {
    print(collections.length(5));
}
"#,
    );
    assert!(
        messages.contains("expected a list"),
        "unexpected error: {messages}"
    );
}

#[test]
fn append_rejects_an_incompatible_element_type() {
    let source = SourceFile::new(
        "p11_append_type.nxl",
        r#"
import std.collections;
fn main() {
    let scores = [41, 67, 55];
    print(collections.append(scores, "ninety"));
}
"#,
    );
    let error =
        nxl_compiler::compile_to_nir(&source).expect_err("a String cannot join a list of Int");
    assert!(
        error.message.contains("cannot mix"),
        "unexpected diagnostic: {error:?}"
    );
}

#[test]
fn append_and_filter_preserve_the_list_type() {
    let accepted = SourceFile::new(
        "p11_list_type_ok.nxl",
        r#"
import std.collections;
fn main() {
    let passing = fn(n: Int) -> Bool { return n >= 2 };
    let grown: [Int] = collections.append([1], 2);
    let kept: [Int] = collections.filter(grown, passing);
    print(collections.length(kept));
}
"#,
    );
    nxl_compiler::compile_to_nir(&accepted).expect("the list type is preserved");

    let rejected = SourceFile::new(
        "p11_list_type_bad.nxl",
        r#"
import std.collections;
fn main() {
    let grown = collections.append([1], 2);
    let wrong: [String] = grown;
    print(wrong);
}
"#,
    );
    nxl_compiler::compile_to_nir(&rejected).expect_err("an [Int] is not a [String]");
}

// ── VM / JavaScript parity ────────────────────────────────────────────────────

#[test]
fn vm_and_javascript_agree_on_the_demo() {
    let vm = vm_output(DEMO).join("\n");
    let js = js_stdout(DEMO);
    assert_eq!(vm, js, "the two backends must produce the same output");
}

#[test]
fn vm_and_javascript_agree_on_structural_contains() {
    let program = r#"
import std.collections;
fn main() {
    print(collections.contains([[1, 2], [3, 4]], [3, 4]));
}
"#;
    assert_eq!(vm_output(program), ["true"]);
    assert_eq!(js_stdout(program), "true");
}

#[test]
fn vm_and_javascript_agree_on_the_error_paths() {
    let program = r#"
import std.collections;
fn main() {
    let not_bool = fn(n: Int) -> Int { return n };
    try {
        let result = collections.filter([1, 2], not_bool);
        print(result);
    } catch error {
        print("filter rejected");
    }
    try {
        let result = collections.map([1, 2], 5);
        print(result);
    } catch error {
        print("map rejected");
    }
}
"#;
    let vm = vm_output(program);
    assert_eq!(vm, ["filter rejected", "map rejected"]);
    assert_eq!(js_stdout(program), vm.join("\n"));
}
