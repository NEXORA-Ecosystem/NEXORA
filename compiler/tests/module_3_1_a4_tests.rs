//! Module 3.1 — A4: static type safety and semantic enforcement.
//!
//! Protects the accepted scope of the static-analysis programme:
//!
//! - Assignment compatibility (bindings, fields, elements, nested places).
//! - Function, method and closure argument validation (type and arity).
//! - Return-type consistency for functions, methods and closures.
//! - Generic and cross-module type substitution consistency.
//! - Reference and ownership interactions with the static type checks.
//! - The exact boundary between a static type and a dynamic (unknown) one.
//! - Consistent diagnostics for invalid programs, on one code per failure
//!   family.
//! - Backend parity: the same program is accepted or rejected on the VM and
//!   on the JavaScript backend, and invalid programs are rejected before
//!   execution.
//!
//! The negative tests prove rejection: the compiler refuses to lower the
//! program, so nothing is ever executed.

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
    let dir = std::env::temp_dir().join(format!("nxl_a4_{name}_{}_{}", std::process::id(), id));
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

fn project_module(dir: &std::path::Path) -> Module {
    let module = nxl_compiler::project::compile_project(&dir.join("src/main.nxl")).unwrap_or_else(
        |diagnostic| {
            panic!(
                "the project should compile, got {}: {}",
                diagnostic.code, diagnostic.message
            )
        },
    );
    module.verify().expect("the lowered module should verify");
    module
}

fn vm_output(module: &Module) -> Vec<String> {
    nxl_compiler::vm::execute(module)
        .expect("the VM should run the module")
        .output
}

fn compile_ok(name: &str, source: &str) -> Module {
    compile_to_nir(&SourceFile::new(name, source)).unwrap_or_else(|diagnostic| {
        panic!(
            "{name} should lower, got {}: {}",
            diagnostic.code, diagnostic.message
        )
    })
}

/// The diagnostic of a program that must be rejected. The program is never
/// lowered, so nothing of it can be executed.
fn compile_err(name: &str, source: &str) -> nxl_compiler::diagnostic::Diagnostic {
    *compile_to_nir(&SourceFile::new(name, source)).expect_err("program should be rejected")
}

fn code_of(name: &str, source: &str) -> String {
    compile_err(name, source).code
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

// ── A4.1: assignment compatibility ──────────────────────────────────────────

#[test]
fn a4_reassignment_must_stay_within_the_declared_type() {
    let module = compile_ok(
        "a4_reassignment_ok.nxl",
        r#"
            fn main() -> Int {
                let mut total: Int = 1;
                total = 2;
                print(total);
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["2"]);

    assert_eq!(
        code_of(
            "a4_reassignment_mismatch.nxl",
            r#"
                fn main() -> Int {
                    let mut total: Int = 1;
                    total = "two";
                    print(total);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_reassignment_of_an_inferred_binding_keeps_its_type() {
    // The initialiser fixes the binding's type, so a later assignment has to
    // match it.
    assert_eq!(
        code_of(
            "a4_reassignment_inferred.nxl",
            r#"
                fn main() -> Int {
                    let mut total = 1;
                    total = "two";
                    print(total);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_reassignment_of_a_dynamic_binding_stays_gradual() {
    // An unannotated parameter has no static type: the assignment cannot be
    // checked, and is not rejected.
    let module = compile_ok(
        "a4_reassignment_dynamic.nxl",
        r#"
            fn widen(value) {
                let mut copy = value;
                copy = 42;
                print(copy);
            }
            fn main() -> Int {
                widen("text");
                return 0;
            }
        "#,
    );
    module.verify().expect("a dynamic binding must verify");
}

// ── A4.2: method argument and parameter type validation ─────────────────────

#[test]
fn a4_method_argument_type_is_checked() {
    let module = compile_ok(
        "a4_method_argument_ok.nxl",
        r#"
            struct Counter { value: Int }
            impl Counter { fn take(amount: Int) -> Int { return amount } }
            fn main() -> Int {
                let c = Counter { value: 1 };
                print(c.take(7));
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["7"]);

    assert_eq!(
        code_of(
            "a4_method_argument_mismatch.nxl",
            r#"
                struct Counter { value: Int }
                impl Counter { fn take(amount: Int) -> Int { return amount } }
                fn main() -> Int {
                    let c = Counter { value: 1 };
                    print(c.take("seven"));
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_method_argument_count_is_checked() {
    let source = r#"
        struct Counter { value: Int }
        impl Counter { fn take(amount: Int) -> Int { return amount } }
        fn main() -> Int {
            let c = Counter { value: 1 };
            print(c.take(1, 2));
            return 0;
        }
    "#;
    assert_eq!(code_of("a4_method_too_many.nxl", source), "NXL2009");

    let source = r#"
        struct Counter { value: Int }
        impl Counter { fn take(amount: Int) -> Int { return amount } }
        fn main() -> Int {
            let c = Counter { value: 1 };
            print(c.take());
            return 0;
        }
    "#;
    assert_eq!(code_of("a4_method_too_few.nxl", source), "NXL2009");
}

#[test]
fn a4_class_method_argument_type_is_checked() {
    assert_eq!(
        code_of(
            "a4_class_method_mismatch.nxl",
            r#"
                class Counter {
                    let value: Int = 0;
                    fn take(amount: Int) -> Int { return amount }
                }
                fn main() -> Int {
                    let c = Counter();
                    print(c.take("seven"));
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_generic_method_argument_is_checked_against_the_instantiation() {
    // The parameter type is substituted before the argument is checked, so the
    // argument must fit the instantiation, not the erased declaration.
    let module = compile_ok(
        "a4_generic_method_argument_ok.nxl",
        r#"
            struct Box<T> { value: T }
            impl Box<T> { fn take(other: T) -> T { return other } }
            fn main() -> Int {
                let b = Box<Int> { value: 1 };
                print(b.take(5));
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["5"]);

    assert_eq!(
        code_of(
            "a4_generic_method_argument_mismatch.nxl",
            r#"
                struct Box<T> { value: T }
                impl Box<T> { fn take(other: T) -> T { return other } }
                fn main() -> Int {
                    let b = Box<Int> { value: 1 };
                    print(b.take("five"));
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_generic_method_reference_parameter_is_substituted() {
    // `&T` becomes `&Int` at the call site: the argument is checked against
    // the substituted reference, not against the erased one.
    let module = compile_ok(
        "a4_generic_method_reference_ok.nxl",
        r#"
            struct Box<T> { value: T }
            impl Box<T> { fn take(other: &T) -> T { return *other } }
            fn main() -> Int {
                let b = Box<Int> { value: 1 };
                let n = 5;
                print(b.take(borrow n));
                return 0;
            }
        "#,
    );
    module
        .verify()
        .expect("a substituted reference parameter must verify");

    assert_eq!(
        code_of(
            "a4_generic_method_reference_mismatch.nxl",
            r#"
                struct Box<T> { value: T }
                impl Box<T> { fn take(other: &String) -> String { return *other } }
                fn main() -> Int {
                    let b = Box<Int> { value: 1 };
                    let n = 5;
                    print(b.take(borrow n));
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_method_arguments_are_checked_across_modules() {
    let dir = write_project(
        "a4_cross_module",
        &[
            (
                "src/app/counter.nxl",
                r#"
                    struct Counter { value: Int }
                    impl Counter { fn take(amount: Int) -> Int { return amount } }
                "#,
            ),
            (
                "src/main.nxl",
                r#"
                    from app.counter import Counter;
                    fn main() -> Int {
                        let c = Counter { value: 1 };
                        print(c.take("seven"));
                        return 0;
                    }
                "#,
            ),
        ],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("the cross-module method call should be rejected");
    assert_eq!(error.code, "NXL2001");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a4_cross_module_method_calls_still_work() {
    let dir = write_project(
        "a4_cross_module_ok",
        &[
            (
                "src/app/counter.nxl",
                r#"
                    struct Counter { value: Int }
                    impl Counter { fn take(amount: Int) -> Int { return amount } }
                "#,
            ),
            (
                "src/main.nxl",
                r#"
                    from app.counter import Counter;
                    fn main() -> Int {
                        let c = Counter { value: 1 };
                        print(c.take(7));
                        return 0;
                    }
                "#,
            ),
        ],
    );
    let module = project_module(&dir);
    assert_eq!(vm_output(&module), vec!["7"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a4_spawned_method_arguments_are_checked() {
    assert_eq!(
        code_of(
            "a4_spawn_method_mismatch.nxl",
            r#"
                struct Counter { value: Int }
                impl Counter { fn take(amount: Int) -> Int { return amount } }
                fn main() -> Int {
                    let c = Counter { value: 1 };
                    let t = spawn(c.take("seven"));
                    print(1);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

// ── A4.3: closure and function-value calls ──────────────────────────────────

#[test]
fn a4_closure_arguments_are_checked() {
    let module = compile_ok(
        "a4_closure_argument_ok.nxl",
        r#"
            fn main() {
                let f = fn(x: Int) -> Int { return x + 1 };
                print(f(1));
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["2"]);

    assert_eq!(
        code_of(
            "a4_closure_argument_mismatch.nxl",
            r#"
                fn main() {
                    let f = fn(x: Int) -> Int { return x + 1 };
                    print(f("one"));
                }
            "#
        ),
        "NXL2001"
    );

    assert_eq!(
        code_of(
            "a4_closure_arity.nxl",
            r#"
                fn main() {
                    let f = fn(x: Int) -> Int { return x + 1 };
                    print(f(1, 2));
                }
            "#
        ),
        "NXL2009"
    );
}

// ── A4.4: return-type consistency ───────────────────────────────────────────

#[test]
fn a4_method_result_type_is_not_dynamic() {
    // The declared result type of a method is used at the call site: the
    // assignment is checked against it instead of against an unknown type.
    assert_eq!(
        code_of(
            "a4_method_result_mismatch.nxl",
            r#"
                struct Counter { value: Int }
                impl Counter { fn get() -> Int { return self.value } }
                fn main() -> Int {
                    let c = Counter { value: 1 };
                    let text: String = c.get();
                    print(text);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_closure_result_type_is_not_dynamic() {
    assert_eq!(
        code_of(
            "a4_closure_result_mismatch.nxl",
            r#"
                fn main() {
                    let f = fn(x: Int) -> Int { return x + 1 };
                    let text: String = f(1);
                    print(text);
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_function_return_type_is_checked() {
    assert_eq!(
        code_of(
            "a4_function_return_mismatch.nxl",
            r#"
                fn f() -> Int { return "text"; }
                fn main() -> Int { print(f()); return 0; }
            "#
        ),
        "NXL2001"
    );
}

// ── A4.5: struct fields, collections and nested places ──────────────────────

#[test]
fn a4_field_and_nested_place_assignments_are_checked() {
    assert_eq!(
        code_of(
            "a4_field_assignment_mismatch.nxl",
            r#"
                struct S { value: Int }
                fn main() -> Int {
                    let mut s = S { value: 1 };
                    s.value = "text";
                    print(s.value);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );

    assert_eq!(
        code_of(
            "a4_nested_field_assignment_mismatch.nxl",
            r#"
                struct Inner { value: Int }
                struct Outer { inner: Inner }
                fn main() -> Int {
                    let mut o = Outer { inner: Inner { value: 1 } };
                    o.inner.value = "text";
                    print(o.inner.value);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_generic_places_keep_their_instantiation() {
    // The field type of an instantiated generic is the substituted one, and a
    // binding keeps the instantiation it was declared with.
    assert_eq!(
        code_of(
            "a4_generic_field_assignment_mismatch.nxl",
            r#"
                struct Box<T> { value: T }
                fn main() -> Int {
                    let mut b = Box<Int> { value: 1 };
                    b.value = "text";
                    print(b.value);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );

    assert_eq!(
        code_of(
            "a4_generic_binding_reassignment_mismatch.nxl",
            r#"
                struct Box<T> { value: T }
                fn main() -> Int {
                    let mut b = Box<Int> { value: 1 };
                    b = Box<String> { value: "text" };
                    print(b.value);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a4_element_assignment_and_reads_are_checked() {
    assert_eq!(
        code_of(
            "a4_element_assignment_mismatch.nxl",
            r#"
                fn main() -> Int {
                    let mut values = [1, 2];
                    values[0] = "text";
                    print(values[0]);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );

    assert_eq!(
        code_of(
            "a4_element_read_mismatch.nxl",
            r#"
                fn main() -> Int {
                    let values = [1, 2];
                    let text: String = values[0];
                    print(text);
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

// ── A4.6: reference and ownership interactions ───────────────────────────────

#[test]
fn a4_mutable_reference_parameter_needs_a_mutable_borrow() {
    assert_eq!(
        code_of(
            "a4_immutable_borrow_to_mutable_parameter.nxl",
            r#"
                fn take(amount: &mut Int) -> Int { return *amount; }
                fn main() -> Int {
                    let mut n = 1;
                    print(take(borrow n));
                    return 0;
                }
            "#
        ),
        "NXL2015"
    );
}

#[test]
fn a4_mutable_borrow_fits_an_immutable_parameter() {
    let module = compile_ok(
        "a4_mutable_borrow_to_immutable_parameter.nxl",
        r#"
            fn take(amount: &Int) -> Int { return *amount; }
            fn main() -> Int {
                let mut n = 1;
                print(take(borrow mut n));
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["1"]);
}

#[test]
fn a4_reference_cannot_fill_an_owned_parameter() {
    assert_eq!(
        code_of(
            "a4_reference_into_owned_parameter.nxl",
            r#"
                fn take(amount: Int) -> Int { return amount; }
                fn main() -> Int {
                    let n = 1;
                    print(take(borrow n));
                    return 0;
                }
            "#
        ),
        "NXL2001"
    );
}

// ── A4.7: the dynamic boundary ──────────────────────────────────────────────

#[test]
fn a4_dynamic_receiver_keeps_the_call_dynamic() {
    // The receiver's type is not known statically, so there is no signature to
    // check the call against. This is the documented dynamic boundary.
    let module = compile_ok(
        "a4_dynamic_receiver.nxl",
        r#"
            struct Counter { value: Int }
            impl Counter { fn get() -> Int { return self.value } }
            fn read(counter) -> Int { return counter.get(); }
            fn main() -> Int {
                print(read(Counter { value: 3 }));
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["3"]);
}

#[test]
fn a4_no_duplicate_dispatch_rules_exist() {
    // NEXORA has no overloading: a duplicate declaration is rejected instead
    // of silently resolved by a dispatch rule.
    assert_eq!(
        code_of(
            "a4_duplicate_function.nxl",
            r#"
                fn f() -> Int { return 1; }
                fn f() -> Int { return 2; }
                fn main() -> Int { return 0; }
            "#
        ),
        "NXL2005"
    );

    assert_eq!(
        code_of(
            "a4_duplicate_method.nxl",
            r#"
                struct S { value: Int }
                impl S { fn get() -> Int { return self.value } }
                impl S { fn get() -> Int { return self.value } }
                fn main() -> Int { return 0; }
            "#
        ),
        "NXL2005"
    );
}

// ── A4.8: diagnostic quality ────────────────────────────────────────────────

#[test]
fn a4_diagnostics_name_source_level_types() {
    let diagnostic = compile_err(
        "a4_diagnostic_rendering.nxl",
        r#"
            struct S { value: Int }
            impl S { fn take(amount: Int) -> Int { return amount } }
            fn main() -> Int {
                let s = S { value: 1 };
                print(s.take("text"));
                return 0;
            }
        "#,
    );
    assert_eq!(diagnostic.code, "NXL2001");
    assert!(
        diagnostic.message.contains("String") && diagnostic.message.contains("Int"),
        "the diagnostic must name the source-level types: {}",
        diagnostic.message
    );
    assert!(
        !diagnostic.message.contains("unresolved"),
        "the diagnostic must not leak an internal identity: {}",
        diagnostic.message
    );
}

#[test]
fn a4_invalid_programs_are_rejected_before_execution() {
    // The program never lowers, so there is no module that could be run.
    let error = compile_err(
        "a4_rejected_before_execution.nxl",
        r#"
            fn main() -> Int {
                let mut total: Int = 1;
                total = "text";
                print(total);
                return 0;
            }
        "#,
    );
    assert_eq!(error.code, "NXL2001");
}

#[test]
fn a4_a_closure_does_not_end_the_enclosing_function() {
    // A closure is a nested body: the enclosing function keeps its own
    // `return` statements.
    let module = compile_ok(
        "a4_closure_in_typed_function.nxl",
        r#"
            fn main() -> Int {
                let f = fn(x: Int) -> Int { return x + 1 };
                print(f(1));
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["2"]);
}

// ── A4.9: backend parity ────────────────────────────────────────────────────

#[test]
fn a4_vm_and_javascript_agree_on_valid_programs() {
    assert_vm_js_parity(
        r#"
            struct Counter { value: Int }
            impl Counter { fn take(amount: Int) -> Int { return amount } }
            fn main() -> Int {
                let mut c = Counter { value: 1 };
                c.value = 2;
                print(c.take(7));
                let f = fn(x: Int) -> Int { return x + 1 };
                print(f(1));
                return 0;
            }
        "#,
    );
}

#[test]
fn a4_javascript_backend_emits_the_same_accepted_programs() {
    let module = compile_ok(
        "a4_js_emission.nxl",
        r#"
            struct Counter { value: Int }
            impl Counter { fn take(amount: Int) -> Int { return amount } }
            fn main() -> Int {
                let c = Counter { value: 1 };
                print(c.take(7));
                return 0;
            }
        "#,
    );
    let artifact = nxl_compiler::backend::compile_js_module(&module)
        .expect("the JavaScript backend should emit the program");
    assert!(
        artifact.source.contains("Counter$take"),
        "the method must be emitted for the JavaScript backend: {}",
        artifact.source
    );
}
