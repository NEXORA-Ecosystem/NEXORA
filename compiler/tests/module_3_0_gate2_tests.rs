//! Module 3.0 Gate 2 — type identity and name resolution regressions.
//!
//! Each test names the work package it protects. Cross-backend tests execute
//! the same NIR module on the VM and through the JavaScript runtime, so parity
//! claims are behavioural rather than structural.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use nxl_compiler::{
    compile_to_nir,
    nir::{Module, Type},
    runtime::{self, Runtime},
    source::SourceFile,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "nxl_gate2_{name}_{}_{}",
        std::process::id(),
        id
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src/app")).unwrap();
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

fn compile_err(name: &str, source: &str) -> nxl_compiler::diagnostic::Diagnostic {
    compile_to_nir(&SourceFile::new(name, source))
        .expect_err("program should be rejected")
}

fn vm_output(module: &Module) -> Vec<String> {
    nxl_compiler::vm::execute(module)
        .expect("the VM should run the module")
        .output
}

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

// ── WP-1: canonical name and import resolution ───────────────────────────────

#[test]
fn wp1_dotted_and_module_alias_types_are_one_identity() {
    let dir = scratch("wp1");
    std::fs::write(
        dir.join("src/app/math.nxl"),
        r#"struct Box<T> { value: T }"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.nxl"),
        r#"
            from app.math import Box;
            import app.math as m;
            fn dotted(x: app.math.Box<Int>) -> Int { return x.value }
            fn aliased(x: m.Box<Int>) -> Int { return x.value }
            fn selected(x: Box<Int>) -> Int { return x.value }
            let b: Box<Int> = Box<Int> { value: 7 };
            print(dotted(b));
            print(aliased(b));
            print(selected(b));
        "#,
    )
    .unwrap();
    let module = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect("dotted, aliased and selected names should compile");
    module.verify().expect("all three spellings must agree");
    assert_eq!(vm_output(&module), vec!["7", "7", "7"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn wp1_nested_generic_annotations_preserve_identity() {
    let dir = scratch("wp1nested");
    std::fs::write(
        dir.join("src/app/math.nxl"),
        r#"struct Box<T> { value: T } struct Pair<T> { inner: Box<T> }"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.nxl"),
        r#"
            from app.math import Box, Pair;
            fn nested(x: app.math.Pair<Int>) -> Int { return x.inner.value }
            let p: Pair<Int> = Pair<Int> { inner: Box<Int> { value: 9 } };
            print(nested(p));
        "#,
    )
    .unwrap();
    let module = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect("nested qualified generics should compile");
    assert_eq!(vm_output(&module), vec!["9"]);
    std::fs::remove_dir_all(&dir).ok();
}

// ── WP-2: explicit generic argument precedence ───────────────────────────────

#[test]
fn wp2_user_defined_result_is_valid_as_an_explicit_argument() {
    let module = compile_ok(
        "wp2_result.nxl",
        r#"
            struct Result<T> { value: T }
            fn identity<T>(x: T) -> T { return x }
            let r = identity<Result<Int>>(Result<Int> { value: 1 });
            print(r.value);
        "#,
    );
    assert_eq!(vm_output(&module), vec!["1"]);
}

#[test]
fn wp2_user_defined_two_parameter_array_is_valid_explicitly() {
    let module = compile_ok(
        "wp2_array.nxl",
        r#"
            struct Array<T, U> { first: T; second: U }
            fn identity<T>(x: T) -> T { return x }
            let a = identity<Array<Int, String>>(Array<Int, String> { first: 1, second: "x" });
            print(a.second);
        "#,
    );
    assert_eq!(vm_output(&module), vec!["x"]);
}

#[test]
fn wp2_non_generic_user_option_is_valid_explicitly() {
    let module = compile_ok(
        "wp2_option.nxl",
        r#"
            struct Option { value: Int }
            fn identity<T>(x: T) -> T { return x }
            let o = identity<Option>(Option { value: 5 });
            print(o.value);
        "#,
    );
    assert_eq!(vm_output(&module), vec!["5"]);
}

#[test]
fn wp2_builtin_arity_diagnostics_remain_accurate() {
    let diagnostic = compile_err(
        "wp2_builtin.nxl",
        r#"
            fn identity<T>(x: T) -> T { return x }
            let o = identity<Result<Int>>(1);
            print(o);
        "#,
    );
    assert_eq!(diagnostic.code, "NXL2001");
    assert!(
        diagnostic.message.contains("expects 2"),
        "{}",
        diagnostic.message
    );
}

// ── WP-3: cross-module implementation resolution ─────────────────────────────

#[test]
fn wp3_imported_trait_struct_and_impl_satisfy_a_bound() {
    let dir = scratch("wp3imported");
    std::fs::write(
        dir.join("src/app/model.nxl"),
        r#"
            interface Greeter { fn greet() -> String; }
            struct Person { name: String }
            impl Greeter for Person { fn greet() -> String { return "hi"; } }
        "#,
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.nxl"),
        r#"
            from app.model import Greeter, Person;
            fn keep<T>(value: T) -> T where T: Greeter { return value; }
            let p: Person = Person { name: "ada" };
            let q: Person = keep(p);
            print(q.name);
            print(q.greet());
        "#,
    )
    .unwrap();
    let module = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect("an imported implementation should satisfy the bound");
    assert_eq!(vm_output(&module), vec!["ada", "hi"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn wp3_entry_impl_for_an_imported_type_is_resolved() {
    let dir = scratch("wp3entry");
    std::fs::write(
        dir.join("src/app/model.nxl"),
        r#"struct Person { name: String }"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.nxl"),
        r#"
            from app.model import Person;
            interface Greeter { fn greet() -> String; }
            impl Greeter for Person { fn greet() -> String { return "yo"; } }
            fn keep<T>(value: T) -> T where T: Greeter { return value; }
            let p: Person = Person { name: "bob" };
            let q: Person = keep(p);
            print(q.greet());
        "#,
    )
    .unwrap();
    let module = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect("an entry implementation for an imported type should resolve");
    assert_eq!(vm_output(&module), vec!["yo"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn wp3_missing_implementation_is_still_rejected() {
    let diagnostic = compile_err(
        "wp3missing.nxl",
        r#"
            interface Greeter { fn greet() -> String; }
            struct Other { value: Int }
            fn keep<T>(value: T) -> T where T: Greeter { return value; }
            let o: Other = Other { value: 1 };
            print(keep(o).value);
        "#,
    );
    assert_eq!(diagnostic.code, "NXL2014");
}

// ── WP-4: type identity and collision protection ────────────────────────────

#[test]
fn wp4_generic_parameter_identity_is_not_a_nominal_type_identity() {
    let module = compile_ok(
        "wp4_param.nxl",
        r#"
            struct T { value: Int }
            fn identity<T>(value: T) -> T { return value }
            print(1);
        "#,
    );
    let declaration = module
        .type_definitions
        .iter()
        .find(|definition| definition.name == "T")
        .expect("struct T declaration");
    let signature = module
        .signatures
        .iter()
        .find(|signature| signature.name == "identity")
        .expect("identity signature");
    let parameter = signature.parameters[0].1;
    assert!(
        matches!(parameter, Type::Param(id) if id != declaration.id),
        "generic parameter T must not share identity with struct T: {parameter:?}"
    );
}

#[test]
fn wp4_user_type_named_int_is_not_the_primitive() {
    let diagnostic = compile_err(
        "wp4_int.nxl",
        r#"
            struct Int { value: Int }
            fn take(x: Int) -> Int { return x }
            print(take(Int { value: 1 }).value);
        "#,
    );
    assert_eq!(diagnostic.code, "NXL2001");
}

#[test]
fn wp4_reference_identities_distinguish_primitive_and_parameter() {
    let module = compile_ok(
        "wp4_refs.nxl",
        r#"
            fn refs<T>(a: &Int, b: &T, c: &mut T) -> Int { return 1 }
            print(1);
        "#,
    );
    let signature = module
        .signatures
        .iter()
        .find(|signature| signature.name == "refs")
        .expect("refs signature");
    let (_, a) = signature.parameters[0];
    let (_, b) = signature.parameters[1];
    let (_, c) = signature.parameters[2];
    match (a, b, c) {
        (
            Type::Reference(a, false),
            Type::Reference(b, false),
            Type::Reference(c, true),
        ) => {
            assert_ne!(a, b, "&Int and &T must not share a target identity");
            assert_eq!(b, c, "&T and &mut T point at the same target");
            assert_ne!(
                Type::Reference(b, false),
                Type::Reference(c, true),
                "mutability is part of reference identity"
            );
        }
        other => panic!("unexpected reference types: {other:?}"),
    }
}

#[test]
fn wp4_declaration_hash_collision_is_an_explicit_collision_not_a_duplicate() {
    let diagnostic = compile_err(
        "wp4_decl_collision.nxl",
        r#"
            struct diRaRg6 { v: Int }
            struct DDkfozC { v: Int }
            print(1);
        "#,
    );
    assert_eq!(diagnostic.code, "NXL3002");
    assert!(
        diagnostic.message.contains("collision"),
        "{}",
        diagnostic.message
    );
    assert!(
        !diagnostic.message.contains("duplicate"),
        "a hash collision must not masquerade as a duplicate declaration: {}",
        diagnostic.message
    );
}

#[test]
fn wp4_instance_fingerprint_collision_fails_closed() {
    let mut option = "Int".to_owned();
    for _ in 0..7 {
        option = format!("Option<{option}>");
    }
    let mut option_float = "Float".to_owned();
    for _ in 0..7 {
        option_float = format!("Option<{option_float}>");
    }
    let source = format!(
        r#"
            struct Pair<A, B> {{ first: A; second: B }}
            fn a(x: Pair<Int, {option}>) -> Int {{ return 1 }}
            fn b(x: Pair<Int, {option_float}>) -> Int {{ return 2 }}
            print(1);
        "#
    );
    let diagnostic = compile_err("wp4_instance_collision.nxl", &source);
    assert_eq!(diagnostic.code, "NXL3002");
    assert!(
        diagnostic.message.contains("fingerprint"),
        "{}",
        diagnostic.message
    );
}

// ── WP-5: runtime type names and catch parity ────────────────────────────────

#[test]
fn wp5_catch_parity_int_bool_string_array_and_struct() {
    assert_vm_js_parity(
        r#"
            struct AppError { code: Int }
            try { throw 42; } catch e: Int { print("int"); }
            try { throw true; } catch e: Bool { print("bool"); }
            try { throw "boom"; } catch e: String { print("string"); }
            try { throw [1, 2]; } catch e: Array { print("array"); }
            try { throw AppError { code: 7 }; } catch e: AppError { print("struct"); }
        "#,
    );
}

#[test]
fn wp5_module_qualified_struct_catch_matches_in_both_backends() {
    if !Runtime::node_available() {
        return;
    }
    let dir = scratch("wp5module");
    std::fs::write(
        dir.join("src/app/errors.nxl"),
        r#"struct AppError { code: Int }"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.nxl"),
        r#"
            from app.errors import AppError;
            try { throw AppError { code: 3 }; } catch e: AppError { print("qualified"); }
        "#,
    )
    .unwrap();
    let module = nxl_compiler::project::compile_project(&dir.join("src/main.nxl")).unwrap();
    let vm = vm_output(&module);
    let js = runtime::run_module(&module).unwrap();
    assert_eq!(vm, vec!["qualified"]);
    assert_eq!(js.stdout.trim(), "qualified");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn wp5_unsupported_catch_annotations_are_rejected_at_compile_time() {
    let float = compile_err(
        "wp5_float.nxl",
        r#"try { throw 1.0; } catch e: Float { print("f"); }"#,
    );
    assert_eq!(float.code, "NXL2014");
    assert!(float.message.contains("Float"), "{}", float.message);

    let generic = compile_err(
        "wp5_generic.nxl",
        r#"
            struct Box<T> { value: T }
            try { throw Box<Int> { value: 1 }; } catch e: Box<Int> { print("b"); }
        "#,
    );
    assert_eq!(generic.code, "NXL2014");

    let shadow = compile_err(
        "wp5_shadow.nxl",
        r#"
            struct Int { value: Int }
            try { throw Int { value: 1 }; } catch e: Int { print("i"); }
        "#,
    );
    assert_eq!(shadow.code, "NXL2014");
    assert!(
        shadow.message.contains("shadows a primitive"),
        "{}",
        shadow.message
    );
}

// ── WP-6: readable type diagnostics ─────────────────────────────────────────

#[test]
fn wp6_call_diagnostics_render_source_level_type_names() {
    let diagnostic = compile_err(
        "wp6_diag.nxl",
        r#"
            struct Box<T> { value: T }
            fn take(b: Box<Int>) -> Int { return b.value }
            print(take(Box<String> { value: "x" }));
        "#,
    );
    assert_eq!(diagnostic.code, "NXL2001");
    assert!(
        diagnostic.message.contains("Box<Int>"),
        "diagnostic should render the expected source type: {}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("Box<String>"),
        "diagnostic should render the actual source type: {}",
        diagnostic.message
    );
    assert!(
        !diagnostic.message.contains("Generic(") && !diagnostic.message.contains("Instance("),
        "raw identity debug output leaked into the diagnostic: {}",
        diagnostic.message
    );
}

// ── WP-7: documented intentional limitations ────────────────────────────────

#[test]
fn wp7_tuple_annotation_remains_unsupported_runtime_surface() {
    let result = compile_to_nir(&SourceFile::new(
        "wp7_tuple.nxl",
        "fn f(x: (Int, Int)) -> Int { return 1 } print(1);",
    ));
    assert!(
        result.is_err(),
        "tuple values are documented as unsupported; the compiler must reject them"
    );
}
