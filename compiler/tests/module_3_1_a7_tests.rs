//! Module 3.1 — A7: language specification conformance.
//!
//! The specification, the grammar, the compiler and the supported backends
//! must describe one language. This suite holds them together:
//!
//! - Every `nxl` block in the language specification is compiled. A block
//!   that illustrates syntax rather than a program is marked `nxl fragment`
//!   and skipped; every other block must compile.
//! - The forms the grammar accepts are accepted, or refused with the
//!   documented diagnostic when they are deferred.
//! - The semantics the specification states are what the VM and the
//!   JavaScript backend observe.
//!
//! The unresolved deviations are published in
//! `specifications/language-conformance.md`.

use std::path::Path;

use nxl_compiler::{
    compile_to_nir,
    nir::Module,
    runtime::{self, Runtime},
    source::SourceFile,
};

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

fn code_of(name: &str, source: &str) -> String {
    compile_err(name, source).code
}

fn vm_output(module: &Module) -> Vec<String> {
    nxl_compiler::vm::execute(module)
        .expect("the VM should run the module")
        .output
}

/// The same program must observe the same results on the VM and on the
/// JavaScript backend. The check is skipped when Node is not available.
fn assert_vm_js_parity(source: &str, expected: &[&str]) {
    let module = compile_ok("parity.nxl", source);
    assert_eq!(
        vm_output(&module),
        expected,
        "the VM disagrees for:\n{source}"
    );
    if !Runtime::node_available() {
        return;
    }
    let js = runtime::run_module(&module).expect("the JavaScript backend should run the module");
    let js: Vec<String> = js.stdout.lines().map(str::to_owned).collect();
    assert_eq!(js, expected, "JavaScript disagrees for:\n{source}");
}

// ── A7.1: every example in the specification compiles ───────────────────────

/// The `nxl` blocks of the language specification.
fn specification_blocks() -> Vec<(usize, String, bool)> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../specifications/language-specification.md");
    let text = std::fs::read_to_string(path).expect("the language specification must exist");
    let mut blocks = Vec::new();
    let mut current: Option<(usize, Vec<String>, bool)> = None;
    for (index, line) in text.lines().enumerate() {
        match &mut current {
            Some((start, lines, fragment)) => {
                if line.trim_start().starts_with("```") {
                    blocks.push((*start, lines.join("\n"), *fragment));
                    current = None;
                    continue;
                }
                lines.push(line.to_owned());
            }
            None => {
                if let Some(info) = line.strip_prefix("```") {
                    let info = info.trim();
                    if info == "nxl" || info.starts_with("nxl ") {
                        current = Some((index + 1, Vec::new(), info.contains("fragment")));
                    }
                }
            }
        }
    }
    blocks
}

#[test]
fn a7_every_example_in_the_specification_compiles() {
    let blocks = specification_blocks();
    assert!(
        blocks.len() >= 20,
        "the specification must still carry its examples: {}",
        blocks.len()
    );
    for (line, source, fragment) in blocks {
        if fragment {
            // A fragment illustrates syntax; it is not a program.
            continue;
        }
        compile_to_nir(&SourceFile::new("spec.nxl", &source)).unwrap_or_else(|diagnostic| {
            panic!(
                "the specification example at line {line} must compile, got {}: {}",
                diagnostic.code, diagnostic.message
            )
        });
    }
}

#[test]
fn a7_the_specification_marks_its_fragments() {
    // A fragment is a block that references names it does not declare. Every
    // such block must say so, so the conformance suite can tell a fragment
    // from a broken example.
    for (line, source, fragment) in specification_blocks() {
        let compiles = compile_to_nir(&SourceFile::new("spec.nxl", &source)).is_ok();
        if !compiles && !fragment {
            panic!("the specification example at line {line} does not compile and is not marked as a fragment");
        }
    }
}

// ── A7.2: the forms the grammar accepts ─────────────────────────────────────

#[test]
fn a7_the_grammar_forms_are_accepted_or_refused_as_documented() {
    // The forms the grammar defines that the language implements.
    for (name, source) in [
        (
            "export",
            "export fn f() -> Int { return 1; }",
        ),
        (
            "extern",
            "extern \"lib.so\" { fn puts(s: String) -> Int; }",
        ),
        (
            "generic impl",
            "struct Box<T> { value: T } impl Box<T> { fn get() -> T { return self.value } }",
        ),
        (
            "trait impl for an instantiation",
            "struct Box<T> { value: T } interface G { fn g() -> String; } impl G for Box<Int> { fn g() -> String { return \"x\"; } }",
        ),
        (
            "trait instantiation",
            "interface R<T> { fn save(item: T); } struct Repo { n: Int } impl R<Int> for Repo { fn save(item: Int) { print(item); } }",
        ),
        ("borrow mut", "fn main() -> Int { let mut n = 1; let r = borrow mut n; print(*r); return 0; }"),
        ("ref mut", "fn main() -> Int { let mut n = 1; let r = ref mut n; print(*r); return 0; }"),
        ("move", "fn main() -> Int { let n = 1; let m = move n; print(m); return 0; }"),
        ("not", "fn main() -> Int { print(not true); return 0; }"),
        ("where clause", "interface G { fn g() -> String; } fn keep<T>(v: T) -> T where T: G { return v; } fn main() -> Int { return 0; }"),
        ("expression body", "fn square(x: Int) -> Int => x * x fn main() -> Int { print(square(2)); return 0; }"),
        ("channel", "fn main() -> Int { let c = channel<Int>(); print(1); return 0; }"),
        ("async block", "fn main() -> Int { let a = async { return 1; }; print(1); return 0; }"),
        ("const", "fn main() -> Int { const C: Int = 1; print(C); return 0; }"),
        ("class constructor", "class P(name: String) { let name: String; fn init(name: String) { self.name = name; } } fn main() -> Int { let p = P(\"Ada\"); print(p.name); return 0; }"),
        ("actor", "actor A { let v: Int = 0; fn get() -> Int { return self.v; } } fn main() -> Int { let a = A(); print(a.get()); return 0; }"),
        ("enum payload", "enum E { A(Int), B } fn main() -> Int { let e = E.A(1); match e { case A(n) => print(n); case B => print(0) } return 0; }"),
        ("match guard", "fn main() -> Int { match 1 { case v when v > 0 => print(1); case _ => print(0) } return 0; }"),
        ("or pattern", "fn main() -> Int { match 1 { case 1 | 2 => print(1); case _ => print(0) } return 0; }"),
        ("type alias", "type Id = Int; fn main() -> Int { let x: Id = 1; print(x); return 0; }"),
        ("generic alias", "struct B<T> { v: T } type P<T> = B<T>; fn main() -> Int { let p = P<Int> { v: 1 }; print(p.v); return 0; }"),
    ] {
        compile_to_nir(&SourceFile::new("grammar.nxl", source)).unwrap_or_else(|diagnostic| {
            panic!("the grammar form '{name}' must be accepted: {}", diagnostic.message)
        });
    }
}

#[test]
fn a7_the_deferred_grammar_forms_are_refused_as_documented() {
    // The forms the grammar defines that the language defers.
    // P1.2 lowered String-keyed map literals; it is no longer a deferred
    // form. The empty literal is the wildcard `Map(0)`.
    compile_ok(
        "map_literal.nxl",
        "fn main() -> Int { let m = { \"a\": 1 }; print(1); return 0; }",
    );
    for (name, source, code, message) in [
        (
            "in",
            "fn main() -> Int { print(1 in [1, 2]); return 0; }",
            "NXL2001",
            "operator 'in' is not supported yet",
        ),
        (
            "is",
            "fn main() -> Int { print(1 is Int); return 0; }",
            "NXL2001",
            "operator 'is' is not supported yet",
        ),
        (
            "range",
            "fn main() -> Int { print(1..3); return 0; }",
            "NXL2001",
            "operator '..' is not supported yet",
        ),
        (
            "safe navigation",
            "struct S { v: Int } fn main() -> Int { let s = S { v: 1 }; print(s?.v); return 0; }",
            "NXL2007",
            "safe navigation (?.) is not supported yet",
        ),
        (
            "new",
            "class C { let v: Int = 0; } fn main() -> Int { let c = new C(); print(1); return 0; }",
            "NXL2007",
            "class instantiation with `new` is not supported yet",
        ),
        (
            "yield",
            "fn main() -> Int { yield 1; return 0; }",
            "NXL2007",
            "parsed but is not lowered",
        ),
        (
            "unsafe",
            "fn main() -> Int { unsafe { print(1); } return 0; }",
            "NXL2007",
            "parsed but is not lowered",
        ),
        (
            "set literal",
            "fn main() -> Int { let s = { 1, 2 }; print(1); return 0; }",
            "NXL2007",
            "parsed but is not lowered",
        ),
        (
            "tuple literal",
            "fn main() -> Int { let t = (1, 2); print(1); return 0; }",
            "NXL2007",
            "parsed but is not lowered",
        ),
        (
            "array pattern",
            "fn main() -> Int { match [1, 2] { case [a, b] => print(a); case _ => print(0) } return 0; }",
            "NXL2007",
            "tuple and array patterns are not supported yet",
        ),
        (
            "match expression",
            "fn main() -> Int { let v = 1; let r = match v { case 1 => 10; case _ => 20 }; print(r); return 0; }",
            "NXL2007",
            "parsed but is not lowered",
        ),
    ] {
        let diagnostic = compile_err("deferred.nxl", source);
        assert_eq!(diagnostic.code, code, "wrong code for the '{name}' form");
        assert!(
            diagnostic.message.contains(message),
            "the '{name}' diagnostic must mention '{message}': {}",
            diagnostic.message
        );
    }
}

// ── A7.3: the semantics the specification states ────────────────────────────

#[test]
fn a7_the_specified_ownership_rules_are_enforced() {
    assert_eq!(
        code_of(
            "a7_move_then_use.nxl",
            "fn main() -> Int { let n = 1; let m = move n; print(n); return 0; }",
        ),
        "NXL2016"
    );
    assert_eq!(
        code_of(
            "a7_borrow_conflict.nxl",
            "fn main() -> Int { let mut n = 1; let a = borrow mut n; let b = borrow mut n; print(*a); return 0; }",
        ),
        "NXL2015"
    );
    assert_eq!(
        code_of(
            "a7_immutable_binding.nxl",
            "fn main() -> Int { let x = 1; x = 2; return 0; }",
        ),
        "NXL2008"
    );
    assert_eq!(
        code_of(
            "a7_reference_escape.nxl",
            "fn bad() -> &Int { let n = 1; return ref n; } fn main() -> Int { return 0; }",
        ),
        "NXL2017"
    );
}

#[test]
fn a7_the_specified_catch_rules_are_enforced() {
    // A nominal catch annotation matches the runtime type name.
    let module = compile_ok(
        "a7_catch_nominal.nxl",
        r#"
            struct DbError { message: String }
            fn main() -> Int {
                try { throw DbError { message: "boom" }; } catch e: DbError { print(e.message); }
                return 0;
            }
        "#,
    );
    assert_eq!(vm_output(&module), vec!["boom"]);

    // The annotations the runtime cannot distinguish are refused.
    for (name, source) in [
        ("float", "fn main() -> Int { try { throw \"x\"; } catch e: Float { print(1); } return 0; }"),
        ("generic", "struct Box<T> { v: T } fn main() -> Int { try { throw \"x\"; } catch e: Box<Int> { print(1); } return 0; }"),
        ("array", "fn main() -> Int { try { throw \"x\"; } catch e: [Int] { print(1); } return 0; }"),
        ("reference", "fn main() -> Int { try { throw \"x\"; } catch e: &Int { print(1); } return 0; }"),
    ] {
        assert_eq!(
            code_of(&format!("a7_catch_{name}.nxl"), source),
            "NXL2014",
            "the '{name}' catch annotation must be refused"
        );
    }
}

#[test]
fn a7_a_closure_captures_its_environment_on_both_backends() {
    // The JavaScript backend once passed the whole capture array where the
    // captured value was expected; the two backends must agree.
    assert_vm_js_parity(
        r#"
            fn main() -> Int {
                let a = 10;
                let f = fn() -> Int { return a + 1; };
                print(f());
                return 0;
            }
        "#,
        &["11"],
    );
}

#[test]
fn a7_the_specified_string_and_interpolation_behaviour_holds() {
    assert_vm_js_parity(
        r#"
            struct User { name: String }
            fn main() -> Int {
                let user = User { name: "Ada" };
                print("Hello, ${user.name}!");
                print("plain");
                return 0;
            }
        "#,
        &["Hello, Ada!", "plain"],
    );
}

#[test]
fn a7_the_specified_control_flow_behaviour_holds() {
    assert_vm_js_parity(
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
        &["9"],
    );
}

#[test]
fn a7_the_specified_actor_behaviour_holds() {
    assert_vm_js_parity(
        r#"
            actor Counter {
                let count: Int = 0
                fn increment() {
                    self.count += 1
                }
            }
            fn main() -> Int {
                let c = Counter();
                c.increment();
                print(c.count);
                return 0;
            }
        "#,
        &["1"],
    );
}

// ── A7.4: cross-module conformance ─────────────────────────────────────────

#[test]
fn a7_cross_module_identity_and_resolution_are_consistent() {
    let dir = std::env::temp_dir().join(format!("nxl_a7_cross_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src/app")).unwrap();
    std::fs::write(
        dir.join("src/app/box.nxl"),
        r#"
            struct Box<T> { value: T }
            impl Box<T> { fn get() -> T { return self.value } }
            fn identity<T>(value: T) -> T { return value; }
            interface Greeter { fn greet() -> String; }
        "#,
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.nxl"),
        r#"
            from app.box import Box, identity, Greeter;
            import app.box as b;
            fn main() -> Int {
                let boxed = Box<Int> { value: 5 };
                print(boxed.get());
                print(identity<Int>(6));
                print(b.Box<Int> { value: 7 }.value);
                return 0;
            }
        "#,
    )
    .unwrap();
    let module = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect("the cross-module program must compile");
    module
        .verify()
        .expect("the cross-module module must verify");
    assert_eq!(vm_output(&module), vec!["5", "6", "7"]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a7_a_cross_module_type_error_points_at_the_module_that_raised_it() {
    let dir = std::env::temp_dir().join(format!("nxl_a7_cross_err_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src/app")).unwrap();
    std::fs::write(
        dir.join("src/app/box.nxl"),
        "fn make() -> Int {\n    return \"text\";\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.nxl"),
        "from app.box import make;\nfn main() -> Int { print(make()); return 0; }\n",
    )
    .unwrap();
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("the imported module must fail to compile");
    let expected = dir
        .join("src")
        .join("app")
        .join("box.nxl")
        .to_string_lossy()
        .into_owned();
    assert_eq!(error.file.as_deref(), Some(expected.as_str()));
    std::fs::remove_dir_all(&dir).ok();
}

// ── A7.5: the conformance matrix agrees with the compiler ───────────────────

#[test]
fn a7_the_conformance_matrix_classifies_the_deferred_forms() {
    let matrix = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../specifications/language-conformance.md"),
    )
    .expect("the conformance matrix must exist");
    for marker in [
        "| `match` statement |",
        "| `match` expression (`let x = match v { … }`) |",
        "Parsed but not lowered",
        "Specification deviations (Module 3.1, A7)",
    ] {
        assert!(
            matrix.contains(marker),
            "the conformance matrix must contain '{marker}'"
        );
    }
}

#[test]
fn a7_the_grammar_describes_the_accepted_syntax() {
    let grammar = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../specifications/nxl-grammar.ebnf"),
    )
    .expect("the grammar must exist");
    for rule in [
        "exportDeclaration",
        "externBlock",
        "implDeclaration",
        "referenceType",
        "newExpression",
        "orPattern",
        "objectLiteralPath",
        "whereClause",
    ] {
        assert!(grammar.contains(rule), "the grammar must describe '{rule}'");
    }
    // The `?.` accessor and the `borrow mut` form are part of the accepted
    // syntax and must be in the grammar.
    assert!(grammar.contains("\"?.\""));
    assert!(grammar.contains("\"borrow\" [ \"mut\" ]"));
}
