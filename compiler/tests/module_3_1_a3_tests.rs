//! Module 3.1 — A3: complete generic type system.
//!
//! Protects the accepted scope of the generic type-system programme:
//!
//! - Generic functions, generic structs, generic enums and generic aliases.
//! - Generic methods: an `impl` block may declare type parameters
//!   (`impl Box<T>`) or name an instantiation (`impl Greeter for Box<Int>`).
//! - Multiple type parameters and nested generic types.
//! - Explicit generic arguments and generic inference.
//! - Generic constraints (`where T: Bound`) enforced at instantiation.
//! - Cross-module generics, including generic methods.
//! - Type substitution, generic instance identity and generic diagnostics.
//!
//! The strategy is fixed by the specification: generic bodies are checked
//! against erased parameters (type erasure) and every call site instantiates
//! the signature it calls (no monomorphisation of code). These regressions
//! hold both halves of that single strategy in place.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use nxl_compiler::{compile_to_nir, nir::Module, source::SourceFile};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("nxl_a3_{name}_{}_{}", std::process::id(), id));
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

fn compile_err(name: &str, source: &str) -> String {
    compile_to_nir(&SourceFile::new(name, source))
        .err()
        .unwrap_or_else(|| panic!("{name} was accepted but should be rejected"))
        .code
}

const GENERIC_BOX: &str = r#"
    struct Box<T> { value: T }
    impl Box<T> { fn get() -> T { return self.value } }
"#;

// ── A3.1: generic methods ────────────────────────────────────────────────────

#[test]
fn a3_generic_method_returns_the_instantiated_type() {
    let module = compile_ok(
        "a3_generic_method.nxl",
        &format!(
            r#"
                {GENERIC_BOX}
                fn main() -> Int {{
                    let b = Box<Int> {{ value: 5 }};
                    let n = b.get();
                    print(n);
                    return 0;
                }}
            "#
        ),
    );
    module
        .verify()
        .expect("a generic method program must verify");
    assert_eq!(vm_output(&module), vec!["5"]);
}

#[test]
fn a3_generic_method_result_is_checked_against_the_instantiation() {
    // The erased body returns `T`; the call site instantiates it, so the
    // result is `Int` for a `Box<Int>` receiver.
    let module = compile_ok(
        "a3_generic_method_checked.nxl",
        &format!(
            r#"
                {GENERIC_BOX}
                fn main() -> Int {{
                    let b = Box<Int> {{ value: 5 }};
                    let n: Int = b.get();
                    print(n);
                    return 0;
                }}
            "#
        ),
    );
    module.verify().expect("the checked result must verify");

    assert_eq!(
        compile_err(
            "a3_generic_method_wrong_result.nxl",
            &format!(
                r#"
                    {GENERIC_BOX}
                    fn main() -> Int {{
                        let b = Box<Int> {{ value: 5 }};
                        let text: String = b.get();
                        print(text);
                        return 0;
                    }}
                "#
            )
        ),
        "NXL2001"
    );
}

#[test]
fn a3_generic_method_infers_the_receiver_type() {
    // `Box { value: 1 }` infers `Box<Int>`; the method is instantiated with
    // the inferred argument.
    let module = compile_ok(
        "a3_generic_method_inferred.nxl",
        &format!(
            r#"
                {GENERIC_BOX}
                fn main() -> Int {{
                    let b = Box {{ value: 7 }};
                    let n: Int = b.get();
                    print(n);
                    return 0;
                }}
            "#
        ),
    );
    module.verify().expect("the inferred receiver must verify");
    assert_eq!(vm_output(&module), vec!["7"]);
}

#[test]
fn a3_generic_method_supports_multiple_type_parameters() {
    let module = compile_ok(
        "a3_generic_method_two_parameters.nxl",
        r#"
            struct Pair<A, B> { first: A; second: B }
            impl Pair<A, B> { fn first_value() -> A { return self.first } }
            fn main() -> Int {
                let p = Pair<Int, String> { first: 3; second: "x" };
                let n: Int = p.first_value();
                print(n);
                return 0;
            }
        "#,
    );
    module
        .verify()
        .expect("a two-parameter generic method must verify");
    assert_eq!(vm_output(&module), vec!["3"]);
}

#[test]
fn a3_generic_method_rejects_explicit_type_arguments() {
    // The receiver carries the type arguments; a method call cannot add more.
    assert_eq!(
        compile_err(
            "a3_generic_method_type_arguments.nxl",
            &format!(
                r#"
                    {GENERIC_BOX}
                    fn main() -> Int {{
                        let b = Box<Int> {{ value: 1 }};
                        print(b.get<Int>());
                        return 0;
                    }}
                "#
            )
        ),
        "NXL2014"
    );
}

#[test]
fn a3_generic_method_rejects_an_unknown_type() {
    assert_eq!(
        compile_err(
            "a3_generic_method_unknown_type.nxl",
            r#"
                struct Box<T> { value: T }
                impl Box<T> { fn get() -> Missing { return self.value } }
                fn main() -> Int { return 0; }
            "#
        ),
        "NXL2004"
    );
}

#[test]
fn a3_generic_method_rejects_an_undeclared_type_parameter() {
    assert_eq!(
        compile_err(
            "a3_generic_method_unknown_parameter.nxl",
            r#"
                struct Box<T> { value: T }
                impl Box<T> { fn get() -> U { return self.value } }
                fn main() -> Int { return 0; }
            "#
        ),
        "NXL2004"
    );
}

#[test]
fn a3_generic_impl_rejects_a_wrong_type_parameter_count() {
    assert_eq!(
        compile_err(
            "a3_generic_impl_arity.nxl",
            r#"
                struct Box<T> { value: T }
                impl Box<T, U> { fn get() -> T { return self.value } }
                fn main() -> Int { return 0; }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a3_generic_impl_rejects_type_arguments_on_a_plain_type() {
    assert_eq!(
        compile_err(
            "a3_generic_impl_not_generic.nxl",
            r#"
                struct Box { value: Int }
                impl Box<Int> { fn get() -> Int { return self.value } }
                fn main() -> Int { return 0; }
            "#
        ),
        "NXL2001"
    );
}

// ── A3.2: generic implementations of traits and interfaces ──────────────────

#[test]
fn a3_generic_trait_implementation_is_generic() {
    let module = compile_ok(
        "a3_generic_trait_impl.nxl",
        r#"
            interface Greeter { fn greet() -> String; }
            struct Box<T> { value: T }
            impl Greeter for Box<T> { fn greet() -> String { return "generic hello"; } }
            fn main() -> Int {
                let b = Box<Int> { value: 1 };
                print(b.greet());
                return 0;
            }
        "#,
    );
    module
        .verify()
        .expect("a generic trait implementation must verify");
    assert_eq!(vm_output(&module), vec!["generic hello"]);
}

#[test]
fn a3_trait_implementation_on_an_instantiated_generic() {
    let module = compile_ok(
        "a3_trait_impl_instantiation.nxl",
        r#"
            interface Greeter { fn greet() -> String; }
            struct Box<T> { value: T }
            impl Greeter for Box<Int> { fn greet() -> String { return "hello"; } }
            fn main() -> Int {
                let b = Box<Int> { value: 1 };
                print(b.greet());
                return 0;
            }
        "#,
    );
    module
        .verify()
        .expect("a trait implementation on an instantiation must verify");
    assert_eq!(vm_output(&module), vec!["hello"]);
}

#[test]
fn a3_trait_type_arguments_are_checked() {
    let module = compile_ok(
        "a3_trait_type_arguments.nxl",
        r#"
            interface Repository<T> { fn save(item: T); }
            struct Repo { count: Int }
            impl Repository<Int> for Repo { fn save(item: Int) { print(item); } }
            fn main() -> Int {
                let r = Repo { count: 0 };
                r.save(42);
                return 0;
            }
        "#,
    );
    module.verify().expect("a trait instantiation must verify");
    assert_eq!(vm_output(&module), vec!["42"]);

    assert_eq!(
        compile_err(
            "a3_trait_type_arguments_arity.nxl",
            r#"
                interface Repository<T> { fn save(item: T); }
                struct Repo { count: Int }
                impl Repository<Int, String> for Repo { fn save(item: Int) { print(item); } }
                fn main() -> Int { return 0; }
            "#
        ),
        "NXL2001"
    );
}

#[test]
fn a3_trait_and_target_type_parameters_are_both_in_scope() {
    // The trait head and the target head may each declare type parameters;
    // both sets are visible to the impl's methods.
    let module = compile_ok(
        "a3_trait_and_target_parameters.nxl",
        r#"
            interface Repository<T> { fn save(item: T); }
            struct Box<T> { value: T }
            impl Repository<T> for Box<T> { fn save(item: T) { print(item); } }
            fn main() -> Int {
                let b = Box<Int> { value: 5 };
                b.save(9);
                return 0;
            }
        "#,
    );
    module
        .verify()
        .expect("trait and target parameters must verify");
    assert_eq!(vm_output(&module), vec!["9"]);

    assert_eq!(
        compile_err(
            "a3_trait_parameter_arity.nxl",
            r#"
                interface Repository<T> { fn save(item: T); }
                struct Box<T> { value: T }
                impl Repository<T, U> for Box<T> { fn save(item: T) { print(item); } }
                fn main() -> Int { return 0; }
            "#
        ),
        "NXL2001"
    );
}

// ── A3.3: generic constraints ───────────────────────────────────────────────

#[test]
fn a3_generic_method_constraint_is_enforced_at_the_call_site() {
    // The bound is checked against the receiver's type argument.
    assert_eq!(
        compile_err(
            "a3_generic_method_constraint_violated.nxl",
            r#"
                interface Greeter { fn greet() -> String; }
                struct Box<T> { value: T }
                impl Box<T> { fn get() -> T where T: Greeter { return self.value } }
                fn main() -> Int {
                    let b = Box<Int> { value: 5 };
                    print(b.get());
                    return 0;
                }
            "#
        ),
        "NXL2014"
    );
}

#[test]
fn a3_generic_method_constraint_is_accepted_when_satisfied() {
    let module = compile_ok(
        "a3_generic_method_constraint_satisfied.nxl",
        r#"
            interface Greeter { fn greet() -> String; }
            struct Thing { name: String }
            impl Greeter for Thing { fn greet() -> String { return "thing"; } }
            struct Box<T> { value: T }
            impl Box<T> { fn get() -> T where T: Greeter { return self.value } }
            fn main() -> Int {
                let b = Box<Thing> { value: Thing { name: "x" } };
                let t = b.get();
                print(t.name);
                return 0;
            }
        "#,
    );
    module.verify().expect("a satisfied constraint must verify");
    assert_eq!(vm_output(&module), vec!["x"]);
}

// ── A3.4: generic aliases ───────────────────────────────────────────────────

#[test]
fn a3_generic_alias_expands_where_it_is_constructed() {
    let module = compile_ok(
        "a3_generic_alias.nxl",
        &format!(
            r#"
                {GENERIC_BOX}
                type Pair<T> = Box<T>;
                fn main() -> Int {{
                    let p = Pair<Int> {{ value: 5 }};
                    print(p.get());
                    return 0;
                }}
            "#
        ),
    );
    module
        .verify()
        .expect("a generic alias construction must verify");
    assert_eq!(vm_output(&module), vec!["5"]);
}

// ── A3.5: cross-module generics ─────────────────────────────────────────────

#[test]
fn a3_generic_method_works_across_modules() {
    let dir = write_project(
        "a3_cross_module",
        &[
            (
                "src/app/box.nxl",
                r#"
                    struct Box<T> { value: T }
                    impl Box<T> { fn get() -> T { return self.value } }
                    fn identity<T>(value: T) -> T { return value }
                "#,
            ),
            (
                "src/main.nxl",
                r#"
                    from app.box import Box, identity;
                    fn main() -> Int {
                        let b = Box<Int> { value: 5 };
                        print(b.get());
                        print(identity<Int>(7));
                        return 0;
                    }
                "#,
            ),
        ],
    );
    let module = project_module(&dir);
    assert_eq!(vm_output(&module), vec!["5", "7"]);
    std::fs::remove_dir_all(&dir).ok();
}

// ── A3.6: backend behaviour ─────────────────────────────────────────────────

#[test]
fn a3_generic_method_is_emitted_by_the_javascript_backend() {
    let module = compile_ok(
        "a3_generic_method_backend.nxl",
        &format!(
            r#"
                {GENERIC_BOX}
                fn main() -> Int {{
                    let b = Box<Int> {{ value: 5 }};
                    print(b.get());
                    return 0;
                }}
            "#
        ),
    );
    let artifact = nxl_compiler::backend::compile_js_module(&module)
        .expect("the JavaScript backend should emit the program");
    assert!(
        artifact.source.contains("__nxl_methods[\"Box#get\"]"),
        "the generic method must be registered in the method table: {}",
        artifact.source
    );
}

// ── A3.7: the erasure strategy stays single and consistent ─────────────────

#[test]
fn a3_generic_body_is_checked_once_against_erased_parameters() {
    // One erased body serves every instantiation: the body is lowered once
    // and the call site instantiates the signature.
    let module = compile_ok(
        "a3_erased_body.nxl",
        r#"
            fn add<T>(a: T, b: T) -> T { return a + b }
            fn main() -> Int {
                print(add<Int>(1, 2));
                return 0;
            }
        "#,
    );
    module
        .verify()
        .expect("the erased generic body must verify");
    let bodies = module
        .functions
        .iter()
        .filter(|function| function.name == "add")
        .count();
    assert_eq!(
        bodies, 1,
        "a generic body is lowered once, not per instantiation"
    );
    assert_eq!(vm_output(&module), vec!["3"]);
}
