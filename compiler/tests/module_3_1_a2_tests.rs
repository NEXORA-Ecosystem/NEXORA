//! Module 3.1 — A2: canonical names, namespaces and module resolution.
//!
//! Protects the accepted scope of the canonical naming programme:
//!
//! - One authoritative canonical naming model (`module::Type`, with `.` and
//!   `::` spellings converging on one identity).
//! - Consistent module-qualified declaration resolution.
//! - Deterministic imports and aliases.
//! - Nested module paths.
//! - Cross-module types, functions, implementations and constructions.
//! - No silent type-identity changes from shadowing.
//! - Useful unknown-name diagnostics.
//!
//! These regressions build on the Module 3.0 Gate 2 acceptance record; they do
//! not renumber or rewrite the accepted Gate 2 findings.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use nxl_compiler::{compile_to_nir, nir::Module, source::SourceFile};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("nxl_a2_{name}_{}_{}", std::process::id(), id));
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

// ── A2.1: one authoritative canonical naming model ───────────────────────────

#[test]
fn a2_dotted_alias_and_colon_type_spellings_are_one_identity() {
    let dir = write_project(
        "a2_dotted",
        &[
            ("src/app/math.nxl", "struct Box<T> { value: T }"),
            (
                "src/main.nxl",
                r#"
                    from app.math import Box;
                    import app.math as m;
                    fn dotted(x: app.math.Box<Int>) -> Int { return x.value }
                    fn aliased(x: m.Box<Int>) -> Int { return x.value }
                    fn selected(x: Box<Int>) -> Int { return x.value }
                    fn colon(x: app::math::Box<Int>) -> Int { return x.value }
                    let b: Box<Int> = Box<Int> { value: 7 };
                    print(dotted(b));
                    print(aliased(b));
                    print(selected(b));
                    print(colon(b));
                "#,
            ),
        ],
    );
    let module = project_module(&dir);
    module
        .verify()
        .expect("all spellings should resolve to one identity");
    assert_eq!(vm_output(&module), vec!["7", "7", "7", "7"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a2_generic_alias_declared_in_one_module_expands_where_imported() {
    let dir = write_project(
        "a2_alias",
        &[
            (
                "src/app/box.nxl",
                "struct Box<T> { value: T }\ntype Pair<T> = Box<T>",
            ),
            (
                "src/main.nxl",
                r#"
                    from app.box import Pair, Box;
                    fn via_alias(x: Pair<Int>) -> Int { return x.value }
                    let p: Pair<Int> = Box<Int> { value: 21 };
                    print(via_alias(p));
                "#,
            ),
        ],
    );
    let module = project_module(&dir);
    module
        .verify()
        .expect("an imported generic alias should be transparent");
    assert_eq!(vm_output(&module), vec!["21"]);
    std::fs::remove_dir_all(&dir).ok();
}

// ── A2.2: cross-module types, functions, implementations and constructions ────

#[test]
fn a2_cross_module_generic_construction_and_impl_are_canonical() {
    let dir = write_project(
        "a2_cross",
        &[
            ("src/app/math.nxl", "struct Box<T> { value: T }"),
            (
                "src/app/model.nxl",
                "struct Person { name: String }\nstruct Other { note: String }",
            ),
            (
                "src/main.nxl",
                r#"
                    import app.math;
                    import app.model;
                    impl app.model.Other { fn label() -> String { return "other"; } }
                    let b: app::math::Box<Int> = app.math.Box<Int> { value: 3 };
                    let o = app.model.Other { note: "n" };
                    print(b.value);
                    print(o.label());
                "#,
            ),
        ],
    );
    let module = project_module(&dir);
    module
        .verify()
        .expect("cross-module construction and impl should resolve");
    assert_eq!(vm_output(&module), vec!["3", "other"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a2_cross_module_nested_module_call_and_type_use() {
    let dir = write_project(
        "a2_nested",
        &[
            (
                "src/app/core/math.nxl",
                "fn add(a: Int, b: Int) -> Int { return a + b }",
            ),
            (
                "src/main.nxl",
                r#"
                    import app.core.math;
                    print(math.add(1, 2));
                    print(app.core.math.add(3, 4));
                "#,
            ),
        ],
    );
    let module = project_module(&dir);
    module.verify().expect("nested module calls should resolve");
    assert_eq!(vm_output(&module), vec!["3", "7"]);
    std::fs::remove_dir_all(&dir).ok();
}

// ── A2.3: deterministic imports and alias resolution ──────────────────────────

#[test]
fn a2_ambiguous_selected_import_is_rejected() {
    let dir = write_project(
        "a2_ambiguous",
        &[
            ("src/app/a.nxl", "struct Thing { a: Int }"),
            ("src/app/b.nxl", "struct Thing { b: Int }"),
            (
                "src/main.nxl",
                "from app.a import Thing;\nfrom app.b import Thing;\nlet t = Thing { a: 1 };",
            ),
        ],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("a selected name imported twice from different modules must be ambiguous");
    assert_eq!(error.code, "NXL2002");
    assert!(
        error.message.contains("imported name 'Thing' is ambiguous"),
        "{}",
        error.message
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a2_selected_import_of_unknown_name_is_rejected() {
    let dir = write_project(
        "a2_missing_name",
        &[
            (
                "src/app/math.nxl",
                "fn add(a: Int, b: Int) -> Int { return a + b }",
            ),
            (
                "src/main.nxl",
                "from app.math import nope;\nfn f(x: Int) -> Int { return nope(); }",
            ),
        ],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("a selected name the module does not declare must be rejected");
    assert_eq!(error.code, "NXL2002");
    assert!(
        error
            .message
            .contains("no top-level declaration named 'nope'"),
        "{}",
        error.message
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a2_imported_name_colliding_with_local_declaration_is_rejected() {
    let dir = write_project(
        "a2_collision",
        &[
            ("src/app/a.nxl", "struct Thing { a: Int }"),
            (
                "src/main.nxl",
                "from app.a import Thing;\nstruct Thing { local: Int }\nfn make() -> Thing { return Thing { local: 1 }; }",
            ),
        ],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("a selected import must not silently shadow a local declaration");
    assert_eq!(error.code, "NXL2002");
    assert!(error.message.contains("collides"), "{}", error.message);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a2_duplicate_module_alias_is_rejected() {
    let dir = write_project(
        "a2_dup_alias",
        &[
            ("src/app/a.nxl", "fn one() -> Int { return 1 }"),
            ("src/app/b.nxl", "fn two() -> Int { return 2 }"),
            (
                "src/main.nxl",
                "import app.a as m;\nimport app.b as m;\nfn go() -> Int { return m.one(); }",
            ),
        ],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("the second alias must not silently overwrite the first");
    assert_eq!(error.code, "NXL2002");
    assert!(
        error.message.contains("module alias 'm'"),
        "{}",
        error.message
    );
    std::fs::remove_dir_all(&dir).ok();
}

// ── A2.4: functions, types and diagnostics must not share a name ─────────────

#[test]
fn a2_imported_function_is_not_a_type() {
    let dir = write_project(
        "a2_fn_type",
        &[
            (
                "src/app/math.nxl",
                "fn add(a: Int, b: Int) -> Int { return a + b }",
            ),
            (
                "src/main.nxl",
                "from app.math import add;\nfn take(x: add) -> Int { return x }",
            ),
        ],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("an imported function must not become a nominal type");
    assert_eq!(error.code, "NXL2004");
    assert!(
        error.message.contains("unknown type 'add'"),
        "{}",
        error.message
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a2_unknown_module_type_use_points_at_the_missing_module() {
    let dir = write_project(
        "a2_missing_module",
        &[(
            "src/main.nxl",
            "import app.missing;\nlet x: app.missing.Thing = 1;\nprint(x);",
        )],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("a use of a missing module must be diagnosed");
    assert_eq!(error.code, "NXL2004");
    assert!(
        error
            .help
            .as_deref()
            .is_some_and(|help| { help.contains("no module file was loaded for 'app.missing'") }),
        "help should name the missing module file: {:?}",
        error.help
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a2_unknown_cross_module_function_suggests_the_import() {
    let dir = write_project(
        "a2_unknown_fn",
        &[
            (
                "src/app/math.nxl",
                "fn multiply(a: Int, b: Int) -> Int { return a * b }",
            ),
            (
                "src/main.nxl",
                "import app.math;\nfn go() -> Int { return multiplay(2, 3) }",
            ),
        ],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("an unknown call must be diagnosed");
    assert_eq!(error.code, "NXL2002");
    assert!(
        error
            .help
            .as_deref()
            .is_some_and(|help| help.contains("declared in module 'app.math'")),
        "help should suggest the declaring module: {:?}",
        error.help
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a2_unknown_module_function_use_names_the_missing_module() {
    let dir = write_project(
        "a2_missing_fn",
        &[(
            "src/main.nxl",
            "import app.missing;\nprint(missing.nope());",
        )],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("a call through a missing module must be diagnosed");
    assert_eq!(error.code, "NXL2002");
    assert!(
        error
            .help
            .as_deref()
            .is_some_and(|help| help.contains("no module file was loaded for 'app.missing'")),
        "help should name the missing module file: {:?}",
        error.help
    );
    std::fs::remove_dir_all(&dir).ok();
}

// ── A2.5: `module` declarations must match their file ────────────────────────

#[test]
fn a2_module_declaration_must_match_the_file_path() {
    let dir = write_project(
        "a2_module_decl",
        &[
            (
                "src/app/math.nxl",
                "module app.other;\nfn add(a: Int, b: Int) -> Int { return a + b }",
            ),
            ("src/main.nxl", "import app.math;\nprint(math.add(1, 2));"),
        ],
    );
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("a module declaration must name its own module");
    assert_eq!(error.code, "NXL2002");
    assert!(
        error
            .message
            .contains("does not match the file's module path"),
        "{}",
        error.message
    );
    std::fs::remove_dir_all(&dir).ok();
}

// ── A2.6: single-file canonical spellings remain one identity ─────────────────

#[test]
fn a2_single_file_generic_alias_and_container_spellings_are_one_identity() {
    let module = compile_ok(
        "a2_single.nxl",
        r#"
            struct Box<T> { value: T }
            type Pair<T> = Box<T>
            fn via_alias(x: Pair<Int>) -> Int { return x.value }
            let b: Box<Int> = Box<Int> { value: 4 };
            print(via_alias(b));
        "#,
    );
    module
        .verify()
        .expect("canonical spellings should converge");
    assert_eq!(vm_output(&module), vec!["4"]);
}

// ── A2.7: runtime behaviour through the VM is unchanged for valid programs ───

#[test]
fn a2_valid_cross_module_program_runs() {
    let dir = write_project(
        "a2_valid",
        &[
            ("src/app/math.nxl", "struct Box<T> { value: T }"),
            (
                "src/main.nxl",
                r#"
                    from app.math import Box;
                    fn add(a: Int, b: Int) -> Int { return a + b }
                    let b: Box<Int> = Box<Int> { value: 5 };
                    print(b.value);
                    print(add(1, 2));
                "#,
            ),
        ],
    );
    let module = project_module(&dir);
    module
        .verify()
        .expect("the canonical program should verify");
    assert_eq!(vm_output(&module), vec!["5", "3"]);
    std::fs::remove_dir_all(&dir).ok();
}
