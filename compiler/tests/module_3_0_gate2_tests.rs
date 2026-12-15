//! Module 3.0 Gate 2 — type identity and name resolution regressions.
//!
//! Each test names the work package it protects. Cross-backend tests execute
//! the same NIR module on the VM and through the JavaScript runtime, so parity
//! claims are behavioural rather than structural.
//!
//! Gate 1 defect traceability (the original D1-D9 numbering):
//!
//! - D1 — builtin generic arity checked before user declarations:
//!   `wp2_user_defined_result_is_valid_as_an_explicit_argument`,
//!   `wp2_user_defined_two_parameter_array_is_valid_explicitly`,
//!   `wp2_non_generic_user_option_is_valid_explicitly`,
//!   `wp2_builtin_arity_diagnostics_remain_accurate`
//! - D2 — cross-module implementation resolution:
//!   `wp3_imported_trait_struct_and_impl_satisfy_a_bound`,
//!   `wp3_entry_impl_for_an_imported_type_is_resolved`,
//!   `wp3_missing_implementation_is_still_rejected`
//! - D3 — dotted and `::` type identity inconsistency:
//!   `wp1_dotted_and_module_alias_types_are_one_identity`
//! - D4 — generic parameter and nominal type identity collision:
//!   `wp4_generic_parameter_identity_is_not_a_nominal_type_identity`
//! - D5 — generic instance fingerprint collision:
//!   `wp4_instance_fingerprint_collision_fails_closed`
//! - D6 — runtime catch-dispatch inconsistency:
//!   `wp5_catch_parity_int_bool_string_array_and_struct`,
//!   `wp5_module_qualified_struct_catch_matches_in_both_backends`,
//!   `wp5_unsupported_catch_annotations_are_rejected_at_compile_time`
//! - D7 — generic aliases in explicit type arguments:
//!   `wp2_generic_aliases_are_expanded_in_explicit_arguments`
//! - D8 — unreadable internal type diagnostics:
//!   `wp6_call_diagnostics_render_source_level_type_names`,
//!   `wp6_field_and_variant_diagnostics_render_source_level_type_names`,
//!   `wp6_verifier_diagnostics_render_source_level_type_names`
//! - D9 — declaration hash collision handling:
//!   `wp4_declaration_hash_collision_is_an_explicit_collision_not_a_duplicate`
//!
//! Additional Gate 2 findings, reported separately and not renumbered:
//! `wp1_nested_generic_annotations_preserve_identity`,
//! `wp4_user_type_named_int_is_rejected_declaration_is_reserved`,
//! `wp4_reference_identities_distinguish_primitive_and_parameter`,
//! `wp7_nominal_aliases_are_transparent_for_values`,
//! `wp7_tuple_values_remain_unsupported_and_fail_closed`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use nxl_compiler::{
    compile_to_nir,
    nir::{Instruction, Module, Type},
    runtime::{self, Runtime},
    source::SourceFile,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("nxl_gate2_{name}_{}_{}", std::process::id(), id));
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
    *compile_to_nir(&SourceFile::new(name, source)).expect_err("program should be rejected")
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
fn wp4_user_type_named_int_is_rejected_declaration_is_reserved() {
    let diagnostic = compile_err(
        "wp4_int.nxl",
        r#"
            struct Int { value: Int }
            print(1);
        "#,
    );
    assert_eq!(diagnostic.code, "NXL3003");
    assert!(
        diagnostic.message.contains("reserved"),
        "{}",
        diagnostic.message
    );

    let alias = compile_err("wp4_int_alias.nxl", r#"type Int = Bool; print(true);"#);
    assert_eq!(alias.code, "NXL3003");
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
        (Type::Reference(a, false), Type::Reference(b, false), Type::Reference(c, true)) => {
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
    assert!(
        !diagnostic.message.contains("type#") && !diagnostic.message.contains("identity #"),
        "a collision diagnostic must not expose an internal identity: {}",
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
    assert!(
        !diagnostic.message.contains("fingerprint #"),
        "an instance collision must not expose the fingerprint hash: {}",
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
            try { throw 1.0; } catch e: Int { print("whole-float-is-int"); }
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

    // A user `struct Int` is now rejected at declaration time (NXL3003), so a
    // primitive-shadowing declaration can never reach catch position.
    let shadow = compile_err(
        "wp5_shadow.nxl",
        r#"
            struct Int { value: Int }
            try { throw Int { value: 1 }; } catch e: Int { print("i"); }
        "#,
    );
    assert_eq!(shadow.code, "NXL3003");
}

#[test]
fn wp5_numeric_runtime_identity_matches_both_backends() {
    // Part D evidence: integer literals, whole-number float literals, arithmetic
    // results, and the catch decisions they produce. Both backends are asserted
    // against the same explicit output, not merely against each other.
    let source = r#"
        print(1);
        print(1.0);
        print(1.5);
        print(2.0 + 3.0);
        print(4.0 / 2.0);
        print(3.0 / 2.0);
        try { throw 1; } catch e: Int { print("int"); }
        try { throw 1.0; } catch e: Int { print("whole-float"); }
        try { throw 1.5; } catch e: Int { print("fractional-int"); } catch e { print("fractional-bare"); }
        try { throw 2.0 + 3.0; } catch e: Int { print("arith-whole"); }
        try { throw 3.0 / 2.0; } catch e: Int { print("arith-fractional-int"); } catch e { print("arith-fractional-bare"); }
    "#;
    let expected = vec![
        "1",
        "1",
        "1.5",
        "5",
        "2",
        "1.5",
        "int",
        "whole-float",
        "fractional-bare",
        "arith-whole",
        "arith-fractional-bare",
    ];
    let module = compile_ok("wp5_numeric.nxl", source);
    assert_eq!(
        vm_output(&module),
        expected,
        "the VM changed numeric runtime identity"
    );
    if Runtime::node_available() {
        let js =
            runtime::run_module(&module).expect("the JavaScript backend should run the module");
        let js: Vec<String> = js.stdout.lines().map(str::to_owned).collect();
        assert_eq!(
            js, expected,
            "the JavaScript backend changed numeric runtime identity"
        );
    }
}

#[test]
fn wp5_static_int_and_float_distinction_is_preserved() {
    // Runtime identity for numbers is value-based, but static typing still
    // distinguishes Int and Float and rejects implicit conversions.
    assert_eq!(
        compile_err("wp5_int_as_float.nxl", "let x: Float = 1; print(x);").code,
        "NXL2001"
    );
    assert_eq!(
        compile_err("wp5_float_as_int.nxl", "let x: Int = 1.0; print(x);").code,
        "NXL2001"
    );
    assert_eq!(
        compile_err("wp5_mixed_arithmetic.nxl", "print(1 + 2.5);").code,
        "NXL2001"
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

#[test]
fn wp6_field_and_variant_diagnostics_render_source_level_type_names() {
    let field = compile_err(
        "wp6_field_diag.nxl",
        r#"
            struct Box<T> { value: T }
            struct Holder { boxed: Box<Int> }
            let h: Holder = Holder { boxed: Box<String> { value: "x" } };
            print(1);
        "#,
    );
    assert_eq!(field.code, "NXL2001");
    assert!(
        field.message.contains("Box<Int>") && field.message.contains("Box<String>"),
        "field diagnostic should render both source types: {}",
        field.message
    );
    assert!(
        !field.message.contains("unresolved") && !field.message.contains("Instance("),
        "field diagnostic leaked an unresolved identity: {}",
        field.message
    );

    let variant = compile_err(
        "wp6_variant_diag.nxl",
        r#"
            struct Box<T> { value: T }
            enum Wrapped { Value(Box<Int>) }
            let w = Wrapped.Value(Box<String> { value: "x" });
            print(1);
        "#,
    );
    assert_eq!(variant.code, "NXL2001");
    assert!(
        variant.message.contains("Box<Int>") && variant.message.contains("Box<String>"),
        "variant diagnostic should render both source types: {}",
        variant.message
    );
    assert!(
        !variant.message.contains("unresolved") && !variant.message.contains("Instance("),
        "variant diagnostic leaked an unresolved identity: {}",
        variant.message
    );

    // Nested generic arguments keep their full written form in diagnostics.
    let nested = compile_err(
        "wp6_nested_diag.nxl",
        r#"
            struct Box<T> { value: T }
            struct Holder { boxed: Box<Box<Int>> }
            let h: Holder = Holder { boxed: Box<Box<String>> { value: Box<String> { value: "x" } } };
            print(1);
        "#,
    );
    assert_eq!(nested.code, "NXL2001");
    assert!(
        nested.message.contains("Box<Box<Int>>") && nested.message.contains("Box<Box<String>>"),
        "nested generic diagnostic should render the full source types: {}",
        nested.message
    );
    assert!(
        !nested.message.contains("Instance(") && !nested.message.contains("unresolved"),
        "nested generic diagnostic leaked an internal identity: {}",
        nested.message
    );
}

#[test]
fn wp6_verifier_diagnostics_render_source_level_type_names() {
    // The post-lowering verifier has no Lowerer identity tables, only the
    // module's type definitions, so its rendering path is separate. Poison an
    // already-validated array index with a struct value to force a verifier
    // error and inspect the message.
    fn poison_index(
        mut module: Module,
        wanted: fn(&Type) -> bool,
    ) -> nxl_compiler::diagnostic::Diagnostic {
        let poisoned_value = module
            .functions
            .iter()
            .flat_map(|function| function.basic_blocks.iter())
            .flat_map(|block| block.instructions.iter())
            .find_map(|instruction| match instruction {
                Instruction::StructNew { result, ty, .. } if wanted(ty) => Some(*result),
                _ => None,
            })
            .expect("the probe requires a constructed struct value");
        let mut poisoned = false;
        for function in &mut module.functions {
            for block in &mut function.basic_blocks {
                for instruction in &mut block.instructions {
                    if let Instruction::IndexGet { index, .. } = instruction {
                        *index = poisoned_value;
                        poisoned = true;
                    }
                }
            }
        }
        assert!(poisoned, "the probe requires an array index read");
        *module
            .verify()
            .expect_err("a struct value cannot index an array")
    }

    let source = r#"
        struct Flag { on: Bool }
        struct Box<T> { value: T }
        fn main() {
            let flag = Flag { on: true };
            let boxed: Box<Int> = Box<Int> { value: 1 };
            let values = [1, 2];
            print(values[0]);
        }
    "#;

    let nominal = poison_index(compile_ok("wp6_verifier_nominal.nxl", source), |ty| {
        matches!(*ty, Type::Generic(_))
    });
    assert_eq!(nominal.code, "NXL3001");
    assert!(
        nominal.message.contains("Flag"),
        "verifier should render the nominal source type: {}",
        nominal.message
    );
    assert!(
        !nominal.message.contains("Generic(") && !nominal.message.contains("type#"),
        "verifier leaked an internal identity: {}",
        nominal.message
    );

    let instance = poison_index(compile_ok("wp6_verifier_instance.nxl", source), |ty| {
        matches!(*ty, Type::Instance(_, _))
    });
    assert_eq!(instance.code, "NXL3001");
    assert!(
        instance.message.contains("Box<") && instance.message.contains("Int"),
        "verifier should render the generic base and the argument it knows: {}",
        instance.message
    );
    assert!(
        !instance.message.contains("Instance(") && !instance.message.contains("type#"),
        "verifier leaked an internal identity: {}",
        instance.message
    );
}

// ── D7 (generic aliases) and the nominal-alias finding ───────────────────────

#[test]
fn wp7_nominal_aliases_are_transparent_for_values() {
    let module = compile_ok(
        "wp7_alias_transparent.nxl",
        r#"
            type UserId = Int
            fn main() { let id: UserId = 5; print(id); }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["5"]);
}

#[test]
fn wp2_generic_aliases_are_expanded_in_explicit_arguments() {
    let module = compile_ok(
        "wp2_generic_alias.nxl",
        r#"
            struct Box<T> { value: T }
            type Pair<T> = Box<T>
            fn identity<T>(x: T) -> T { return x }
            let b = Box<Int> { value: 1 };
            let c = identity<Pair<Int>>(b);
            print(c.value);
        "#,
    );
    assert_eq!(vm_output(&module), vec!["1"]);
}

// ── WP-7: documented intentional limitations ────────────────────────────────

#[test]
fn wp7_tuple_values_remain_unsupported_and_fail_closed() {
    // Tuple *annotations* are accepted for resolution, but tuple values and
    // tuple runtime support are documented limitations. Constructing one must
    // fail rather than silently producing an untyped value.
    let result = compile_to_nir(&SourceFile::new(
        "wp7_tuple.nxl",
        "let t: (Int, Int) = (1, 2); print(1);",
    ));
    assert!(
        result.is_err(),
        "tuple values are documented as unsupported; the compiler must reject them"
    );
}
