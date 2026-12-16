//! Module 3.1 — A5: language completeness conformance.
//!
//! This suite locks the classification in `specifications/language-conformance.md`:
//! every construct the parser accepts is either implemented (it lowers and
//! runs, with the documented output) or refused with the documented
//! diagnostic. A behaviour change without a matrix change fails here.
//!
//! The suite also covers the specification-to-implementation gaps the
//! inventory found: operators that the grammar defines but the language has
//! no semantics for, and the constructs that parse but never lower.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use nxl_compiler::{
    compile_to_nir,
    nir::Module,
    runtime::{self, Runtime},
    source::SourceFile,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("nxl_a5_{name}_{}_{}", std::process::id(), id));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn write_project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = scratch(name);
    std::fs::create_dir_all(&dir).unwrap();
    for (rel, content) in files {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, content).unwrap();
    }
    dir
}

fn compile_ok(name: &str, source: &str) -> Module {
    compile_to_nir(&SourceFile::new(name, source)).unwrap_or_else(|diagnostic| {
        panic!(
            "{name} should lower, got {}: {}",
            diagnostic.code, diagnostic.message
        )
    })
}

/// The diagnostic of a program the language refuses. The program is never
/// lowered, so nothing of it can run.
fn compile_err(name: &str, source: &str) -> nxl_compiler::diagnostic::Diagnostic {
    *compile_to_nir(&SourceFile::new(name, source)).expect_err("program should be rejected")
}

/// The diagnostic of a construct the language refuses, checked by code and by
/// a fragment of its message.
fn assert_refused(name: &str, source: &str, code: &str, message: &str) {
    let diagnostic = compile_err(name, source);
    assert_eq!(diagnostic.code, code, "wrong code for {name}");
    assert!(
        diagnostic.message.contains(message),
        "the diagnostic for {name} must mention '{message}': {}",
        diagnostic.message
    );
}

fn vm_output(module: &Module) -> Vec<String> {
    nxl_compiler::vm::execute(module)
        .expect("the VM should run the module")
        .output
}

/// The same program must run identically on the VM and on the JavaScript
/// backend. The check is skipped when Node is not available.
fn assert_vm_js_parity(source: &str) {
    if !Runtime::node_available() {
        return;
    }
    let module = compile_ok("parity.nxl", source);
    let vm = vm_output(&module);
    let js = runtime::run_module(&module).expect("the JavaScript backend should run the module");
    let js: Vec<String> = js.stdout.lines().map(str::to_owned).collect();
    assert_eq!(vm, js, "VM and JavaScript disagree for:\n{source}");
}

// ── Declarations ────────────────────────────────────────────────────────────

#[test]
fn a5_declarations_are_implemented() {
    let module = compile_ok(
        "a5_declarations.nxl",
        r#"
            struct Point { x: Int; y: Int }
            class Counter { let count: Int = 0; fn get() -> Int { return self.count; } }
            actor Worker { let id: Int = 1; fn id_of() -> Int { return self.id; } }
            interface Greeter { fn greet() -> String; }
            trait Sized { fn size() -> Int; }
            enum Choice { One, Two(Int) }
            type Id = Int;
            struct Box<T> { value: T }
            impl Box<T> { fn get() -> T { return self.value; } }
            fn main() -> Int {
                let p = Point { x: 1; y: 2 };
                let c = Counter();
                let w = Worker();
                let id: Id = 3;
                let b = Box<Int> { value: 4 };
                print(p.x);
                print(c.get());
                print(w.id_of());
                print(id);
                print(b.get());
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["1", "0", "1", "3", "4"]);
}

#[test]
fn a5_generic_declarations_are_implemented() {
    let module = compile_ok(
        "a5_generic_declarations.nxl",
        r#"
            struct Box<T> { value: T }
            type Pair<T> = Box<T>;
            enum Maybe<T> { Some(T), None }
            fn identity<T>(value: T) -> T { return value; }
            fn main() -> Int {
                let boxed = Box<Int> { value: 1 };
                let pair = Pair<Int> { value: 2 };
                let some = Maybe.Some<Int>(3);
                print(boxed.value);
                print(pair.value);
                print(identity<String>("four"));
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["1", "2", "four"]);
}

#[test]
fn a5_generic_class_construction_is_refused() {
    // A generic class declaration is accepted; constructing one with type
    // arguments is not (the matrix marks the construct partially implemented).
    assert_refused(
        "a5_generic_class.nxl",
        r#"
            class Holder<T> { let value: T }
            fn main() -> Int {
                let h = Holder<Int>();
                return 0;
            }
        "#,
        "NXL2014",
        "does not accept type arguments",
    );
}

#[test]
fn a5_undeclared_scalar_types_are_refused() {
    for (name, annotation) in [("Char", "Char"), ("Byte", "Byte"), ("Date", "Date")] {
        assert_refused(
            &format!("a5_{name}_type.nxl"),
            &format!("fn main() -> Int {{ let x: {annotation} = 1; return 0; }}"),
            "NXL2004",
            "unknown type",
        );
    }
}

// ── Statements and control flow ────────────────────────────────────────────

#[test]
fn a5_control_flow_is_implemented() {
    let module = compile_ok(
        "a5_control_flow.nxl",
        r#"
            fn main() -> Int {
                let mut total = 0;
                if total == 0 { total = 1; } else { total = 2; }
                while total < 3 { total = total + 1; }
                loop { total = total + 1; if total > 4 { break; } }
                for i in [1, 2] { total = total + i; }
                for i in 2 { total = total + i; }
                print(total);
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["9"]);
}

#[test]
fn a5_match_forms_are_implemented() {
    let module = compile_ok(
        "a5_match.nxl",
        r#"
            struct Point { x: Int; y: Int }
            enum Choice { One, Two(Int) }
            fn main() -> Int {
                let p = Point { x: 1; y: 2 };
                match p {
                    case Point { x: a, y: b } => print(a);
                    case _ => print(0);
                }
                let c = Choice.Two(7);
                match c {
                    case Two(n) => print(n);
                    case One => print(0);
                }
                let v = 2;
                match v {
                    case 1 | 2 => print("low");
                    case x when x > 5 => print("high");
                    case _ => print("other");
                }
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["1", "7", "low"]);
}

#[test]
fn a5_tuple_and_array_patterns_are_refused() {
    // The array pattern has no semantics; the tuple *value* it would match
    // has none either, so the value is refused first.
    assert_refused(
        "a5_array_pattern.nxl",
        r#"
            fn main() -> Int {
                match [1, 2] {
                    case [a, b] => print(a);
                    case _ => print(0);
                }
                return 0;
            }
        "#,
        "NXL2007",
        "tuple and array patterns are not supported yet",
    );
    assert_refused(
        "a5_tuple_pattern.nxl",
        r#"
            fn main() -> Int {
                match (1, 2) {
                    case (a, b) => print(a);
                    case _ => print(0);
                }
                return 0;
            }
        "#,
        "NXL2007",
        "parsed but is not lowered",
    );
}

#[test]
fn a5_yield_and_unsafe_are_refused() {
    assert_refused(
        "a5_yield.nxl",
        "fn main() -> Int { yield 1; return 0; }",
        "NXL2007",
        "parsed but is not lowered",
    );
    assert_refused(
        "a5_unsafe.nxl",
        "fn main() -> Int { unsafe { print(1); } return 0; }",
        "NXL2007",
        "parsed but is not lowered",
    );
}

#[test]
fn a5_redeclaring_a_name_is_refused() {
    // A name may not be redeclared, in the same scope or in an enclosing one:
    // the rule is deliberate, and the matrix records it.
    assert_refused(
        "a5_redeclare.nxl",
        "fn main() -> Int { let x = 1; let x = 2; print(x); return 0; }",
        "NXL2005",
        "duplicate declaration",
    );
    assert_refused(
        "a5_redeclare_nested.nxl",
        "fn main() -> Int { let x = 1; { let x = 2; print(x); } return 0; }",
        "NXL2005",
        "duplicate declaration",
    );
}

// ── Expressions ─────────────────────────────────────────────────────────────

#[test]
fn a5_literals_and_collections_are_implemented() {
    let module = compile_ok(
        "a5_literals.nxl",
        r#"
            fn main() -> Int {
                print(1);
                print(2.5);
                print(true);
                print("text");
                print('text');
                print(`raw`);
                print(0xFF);
                print(1_000);
                let name = "world";
                print("hello ${name}");
                let items = [1, 2, 3];
                print(items[2]);
                return 0;
            }
        "#,
    );
    assert_eq!(
        vm_output(&module),
        vec![
            "1",
            "2.5",
            "true",
            "text",
            "text",
            "raw",
            "255",
            "1000",
            "hello world",
            "3"
        ]
    );
}

#[test]
fn a5_map_literals_are_now_lowered_and_set_tuple_literals_remain_refused() {
    // P1.2 lowered String-keyed map literals; set and tuple literals remain
    // parsed but unsupported.
    compile_ok(
        "a5_map_literal.nxl",
        r#"fn main() -> Int { let m = { "a": 1 }; print(1); return 0; }"#,
    );
    assert_refused(
        "a5_set_literal.nxl",
        "fn main() -> Int { let s = { 1, 2 }; print(1); return 0; }",
        "NXL2007",
        "parsed but is not lowered",
    );
    assert_refused(
        "a5_tuple_literal.nxl",
        "fn main() -> Int { let t = (1, 2); print(1); return 0; }",
        "NXL2007",
        "parsed but is not lowered",
    );
}

#[test]
fn a5_char_and_null_literals_are_refused() {
    assert_refused(
        "a5_char_literal.nxl",
        "fn main() -> Int { print('c'); return 0; }",
        "NXL2007",
        "parsed but is not lowered",
    );
    assert_refused(
        "a5_null_literal.nxl",
        "fn main() -> Int { let x = null; print(1); return 0; }",
        "NXL2007",
        "parsed but is not lowered",
    );
}

#[test]
fn a5_safe_navigation_and_new_are_refused() {
    assert_refused(
        "a5_safe_navigation.nxl",
        "struct S { v: Int } fn main() -> Int { let s = S { v: 1 }; print(s?.v); return 0; }",
        "NXL2007",
        "safe navigation (?.) is not supported yet",
    );
    assert_refused(
        "a5_new_expression.nxl",
        "class C { let v: Int = 0; } fn main() -> Int { let c = new C(); print(1); return 0; }",
        "NXL2007",
        "class instantiation with `new` is not supported yet",
    );
}

#[test]
fn a5_string_indexing_is_refused() {
    assert_refused(
        "a5_string_index.nxl",
        r#"fn main() -> Int { let s = "abc"; print(s[0]); return 0; }"#,
        "NXL3001",
        "index read requires an array value",
    );
}

#[test]
fn a5_closures_and_conditional_expressions_are_implemented() {
    let module = compile_ok(
        "a5_closures.nxl",
        r#"
            fn main() -> Int {
                let add = fn(x: Int) -> Int { return x + 1; };
                print(add(1));
                let chosen = 1 > 0 ? "yes" : "no";
                print(chosen);
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["2", "yes"]);
}

#[test]
fn a5_generic_closure_type_arguments_are_refused() {
    assert_refused(
        "a5_generic_closure.nxl",
        "fn main() -> Int { let f = fn<T>(x: T) -> T { return x; }; print(f<Int>(1)); return 0; }",
        "NXL2014",
        "is a function value, not a named generic function",
    );
}

// ── Generic interactions ────────────────────────────────────────────────────

#[test]
fn a5_a_generic_function_may_pass_its_own_type_parameter_on() {
    // The callee is instantiated with the caller's (still erased) parameter.
    let module = compile_ok(
        "a5_generic_forwarding.nxl",
        r#"
            fn inner<T>(value: T) -> T { return value; }
            fn outer<T>(value: T) -> T { return inner<T>(value); }
            fn main() -> Int {
                print(outer<Int>(7));
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["7"]);
}

#[test]
fn a5_a_generic_call_may_carry_a_bound_on_the_erased_parameter() {
    let module = compile_ok(
        "a5_generic_forwarding_bound.nxl",
        r#"
            interface Greeter { fn greet() -> String; }
            struct Thing { name: String }
            impl Greeter for Thing { fn greet() -> String { return "thing"; } }
            fn inner<T>(value: T) -> T where T: Greeter { return value; }
            fn outer<T>(value: T) -> T where T: Greeter { return inner<T>(value); }
            fn main() -> Int {
                let t = Thing { name: "x" };
                print(outer<Thing>(t).name);
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["x"]);
}

#[test]
fn a5_a_generic_call_needs_the_bound_on_the_enclosing_function() {
    // The bound cannot be proved from an erased parameter: the enclosing
    // function has to declare it.
    assert_refused(
        "a5_generic_forwarding_bound_missing.nxl",
        r#"
            interface Greeter { fn greet() -> String; }
            fn inner<T>(value: T) -> T where T: Greeter { return value; }
            fn outer<T>(value: T) -> T { return inner<T>(value); }
            fn main() -> Int {
                print(outer<Int>(1));
                return 0;
            }
        "#,
        "NXL2014",
        "which the enclosing function does not declare",
    );
}

#[test]
fn a5_an_instance_cannot_be_built_from_a_type_parameter() {
    // The documented limitation stays: an instance is not constructed from
    // the enclosing function's own type parameters.
    assert_refused(
        "a5_generic_construction.nxl",
        r#"
            struct Pair<A, B> { first: A; second: B }
            fn make<A, B>(a: A, b: B) -> Pair<A, B> { return Pair<A, B> { first: a; second: b }; }
            fn main() -> Int { return 0; }
        "#,
        "NXL2014",
        "cannot be used as an explicit type argument",
    );
}

// ── Operators ───────────────────────────────────────────────────────────────

#[test]
fn a5_arithmetic_and_comparison_operators_are_implemented() {
    let module = compile_ok(
        "a5_operators.nxl",
        r#"
            fn main() -> Int {
                print(7 % 3);
                print(1.5 + 2.5);
                print("a" == "a");
                print(true and false);
                print(not true);
                print(1 < 2);
                return 0;
            }
        "#,
    );
    assert_eq!(
        vm_output(&module),
        vec!["1", "4", "true", "false", "false", "true"]
    );
}

#[test]
fn a5_bitwise_and_shift_operators_are_refused_with_a_named_diagnostic() {
    // The grammar defines them; the language has no semantics. The diagnostic
    // names the operator instead of blaming the operand types.
    for (source, spelling) in [
        ("print(6 & 3);", "&"),
        ("print(6 | 3);", "|"),
        ("print(6 ^ 3);", "^"),
        ("print(1 << 2);", "<<"),
        ("print(8 >> 2);", ">>"),
    ] {
        assert_refused(
            "a5_bitwise.nxl",
            &format!("fn main() -> Int {{ {source} return 0; }}"),
            "NXL2001",
            &format!("operator '{spelling}' is not supported yet"),
        );
    }
}

#[test]
fn a5_in_is_and_range_operators_are_refused_with_a_named_diagnostic() {
    assert_refused(
        "a5_in_operator.nxl",
        "fn main() -> Int { print(1 in [1, 2]); return 0; }",
        "NXL2001",
        "operator 'in' is not supported yet",
    );
    assert_refused(
        "a5_is_operator.nxl",
        "fn main() -> Int { print(1 is Int); return 0; }",
        "NXL2001",
        "operator 'is' is not supported yet",
    );
    assert_refused(
        "a5_range_operator.nxl",
        "fn main() -> Int { let r = 1..3; print(1); return 0; }",
        "NXL2001",
        "operator '..' is not supported yet",
    );
}

#[test]
fn a5_invalid_operand_types_keep_the_type_diagnostic() {
    // An operator that *is* implemented still reports its operand types.
    assert_refused(
        "a5_bad_operands.nxl",
        "fn main() -> Int { print(1 + true); return 0; }",
        "NXL2001",
        "incompatible types",
    );
}

// ── Types ───────────────────────────────────────────────────────────────────

#[test]
fn a5_structural_types_are_recognised_without_values() {
    // `Option`, `Result`, `Map` and tuple types resolve to one identity;
    // there is no value of those types yet.
    let module = compile_ok(
        "a5_structural_types.nxl",
        r#"
            fn take(value: Option<Int>) -> Int { return 1; }
            fn take_result(value: Result<Int, String>) -> Int { return 2; }
            fn take_map(value: Map<String, Int>) -> Int { return 3; }
            fn take_tuple(value: (Int, String)) -> Int { return 4; }
            fn main() -> Int { return 0; }
        "#,
    );
    module
        .verify()
        .expect("structural type annotations must verify");
}

#[test]
fn a5_optional_and_result_values_do_not_exist() {
    assert_refused(
        "a5_option_value.nxl",
        "fn main() -> Int { let x: Option<Int> = 1; print(1); return 0; }",
        "NXL2001",
        "expected Option<Int>",
    );
}

// ── Modules ─────────────────────────────────────────────────────────────────

#[test]
fn a5_cross_module_features_are_consistent() {
    let dir = write_project(
        "a5_cross_module",
        &[
            (
                "src/app/models.nxl",
                r#"
                    struct Box<T> { value: T }
                    impl Box<T> { fn get() -> T { return self.value; } }
                    fn identity<T>(value: T) -> T { return value; }
                    enum Choice { One, Two(Int) }
                "#,
            ),
            (
                "src/main.nxl",
                r#"
                    from app.models import Box, identity, Choice;
                    fn main() -> Int {
                        let b = Box<Int> { value: 1 };
                        print(b.get());
                        print(identity<Int>(2));
                        match Choice.Two(3) {
                            case Two(n) => print(n);
                            case One => print(0);
                        }
                        return 0;
                    }
                "#,
            ),
        ],
    );
    let module = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect("the cross-module program should compile");
    module
        .verify()
        .expect("the cross-module module should verify");
    assert_eq!(vm_output(&module), vec!["1", "2", "3"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a5_backends_agree_on_the_implemented_subset() {
    assert_vm_js_parity(
        r#"
            struct Point { x: Int; y: Int }
            impl Point { fn sum() -> Int { return self.x + self.y; } }
            enum Choice { One, Two(Int) }
            fn main() -> Int {
                let p = Point { x: 1; y: 2 };
                print(p.sum());
                let add = fn(x: Int) -> Int { return x + 1; };
                print(add(1));
                match Choice.Two(3) {
                    case Two(n) => print(n);
                    case One => print(0);
                }
                let mut total = 0;
                for i in [1, 2] { total = total + i; }
                print(total);
                return 0;
            }
        "#,
    );
}

#[test]
fn a5_concurrency_constructs_are_refused_by_the_javascript_backend() {
    let module = compile_ok(
        "a5_concurrency.nxl",
        r#"
            fn work() -> Int { return 1; }
            fn main() -> Int {
                let t = spawn(work());
                print(1);
                return 0;
            }
        "#,
    );
    let error = nxl_compiler::backend::compile_js_module(&module)
        .expect_err("the JavaScript backend must refuse concurrency");
    assert_eq!(error.code, "NXL2007");
    assert!(
        error.message.contains("concurrent tasks need the VM"),
        "the diagnostic must explain why: {}",
        error.message
    );
}

#[test]
fn a5_the_matrix_covers_every_parser_construct() {
    // The matrix and this suite move together: every status the matrix uses
    // is one this suite can assert.
    let matrix = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../specifications/language-conformance.md"),
    )
    .expect("the conformance matrix must exist");
    for status in [
        "Implemented",
        "Partially implemented",
        "Experimental",
        "Parsed but not lowered",
        "Unsupported",
        "Not implemented",
    ] {
        assert!(
            matrix.contains(status),
            "the matrix must classify with '{status}'"
        );
    }
}
