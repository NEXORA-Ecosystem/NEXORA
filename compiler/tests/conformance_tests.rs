//! Programme C2 Phase 1 - the executable conformance matrix.
//!
//! Every row has a stable ID (`LC-###`) and is executed here: positive rows run
//! on the VM (and on the JavaScript backend where declared), negative rows are
//! refused with their exact `NXL####` diagnostic, and backend-specific rows
//! assert the declared refusal. The IDs and backend declarations are also
//! published in `specifications/language-conformance.md` and
//! `specifications/backend-capability-matrix.md`; tests below fail if any of
//! the three diverge or if a row has no executable check.
//!
//! This complements `module_3_1_a5_tests.rs`, which locks the full prose matrix
//! row by row. This harness adds machine-readable IDs, backend declarations and
//! document consistency checks.

use std::collections::{BTreeMap, BTreeSet};

use nxl_compiler::runtime::{self, Runtime};
use nxl_compiler::source::SourceFile;
use nxl_compiler::{backend, compile_to_nir, vm, wasm_backend};

/// What a backend does with a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Backend {
    /// Compiled and executed by this harness.
    Run,
    /// Compiled by this harness; execution is covered by that backend's suite.
    Compile,
    /// Refused by that backend with the row's documented diagnostic code.
    Refused,
    /// Known, documented divergence: the backend runs but disagrees with the
    /// VM. Locked by the harness so any change (fix or new breakage) is
    /// visible; fixing it is a runtime-workstream task.
    KnownDivergence,
    /// Not declared for this backend (yet).
    NotDeclared,
}

impl Backend {
    fn as_str(self) -> &'static str {
        match self {
            Backend::Run => "run",
            Backend::Compile => "compile",
            Backend::Refused => "refused",
            Backend::KnownDivergence => "diverges",
            Backend::NotDeclared => "n/a",
        }
    }
}

enum Check {
    /// Compiles and runs, producing exactly these output lines.
    Runs {
        source: &'static str,
        output: &'static [&'static str],
    },
    /// Is refused during lowering with exactly this diagnostic code.
    LoweringRefused {
        source: &'static str,
        code: &'static str,
    },
    /// Lowers, then fails at VM runtime with exactly this diagnostic code.
    RuntimeDiagnostic {
        source: &'static str,
        code: &'static str,
    },
    /// Lowers for the VM, but is refused by every backend declaring
    /// `Backend::Refused` with exactly this diagnostic code.
    BackendRefused {
        source: &'static str,
        code: &'static str,
    },
}

struct Row {
    id: &'static str,
    construct: &'static str,
    area: &'static str,
    check: Check,
    js: Backend,
    wasm: Backend,
    native: Backend,
}

const fn runs(
    id: &'static str,
    construct: &'static str,
    area: &'static str,
    source: &'static str,
    output: &'static [&'static str],
) -> Row {
    Row {
        id,
        construct,
        area,
        check: Check::Runs { source, output },
        js: Backend::Run,
        wasm: Backend::NotDeclared,
        native: Backend::NotDeclared,
    }
}

const fn refuses(
    id: &'static str,
    construct: &'static str,
    area: &'static str,
    source: &'static str,
    code: &'static str,
) -> Row {
    Row {
        id,
        construct,
        area,
        check: Check::LoweringRefused { source, code },
        js: Backend::NotDeclared,
        wasm: Backend::NotDeclared,
        native: Backend::NotDeclared,
    }
}

const fn runtime_diagnostic(
    id: &'static str,
    construct: &'static str,
    area: &'static str,
    source: &'static str,
    code: &'static str,
) -> Row {
    Row {
        id,
        construct,
        area,
        check: Check::RuntimeDiagnostic { source, code },
        js: Backend::NotDeclared,
        wasm: Backend::NotDeclared,
        native: Backend::NotDeclared,
    }
}

const fn backend_refuses(
    id: &'static str,
    construct: &'static str,
    area: &'static str,
    source: &'static str,
    code: &'static str,
) -> Row {
    Row {
        id,
        construct,
        area,
        check: Check::BackendRefused { source, code },
        js: Backend::Refused,
        wasm: Backend::NotDeclared,
        native: Backend::Refused,
    }
}

/// The matrix. IDs are permanent: never renumber or reuse one.
const ROWS: &[Row] = &[
    // Declarations
    runs("LC-001", "let binding", "Declarations", "let x = 1; print(x);", &["1"]),
    runs(
        "LC-002",
        "function declaration",
        "Declarations",
        "fn double(n: Int) -> Int { return n * 2; } print(double(21));",
        &["42"],
    ),
    runs(
        "LC-003",
        "struct declaration and field access",
        "Declarations",
        "struct P { x: Int; } let p = P { x: 7; }; print(p.x);",
        &["7"],
    ),
    runs(
        "LC-004",
        "enum declaration and match",
        "Declarations",
        "enum W { Hi, Bye } let w = W.Hi; match w { case Hi() => print(\"hi\"); case _ => print(\"other\"); }",
        &["hi"],
    ),
    runs(
        "LC-005",
        "class with methods",
        "Declarations",
        "class C { let n: Int = 0; fn bump() { self.n = self.n + 1; } fn read() -> Int { return self.n; } } let mut c = C(); c.bump(); print(c.read());",
        &["1"],
    ),
    runs(
        "LC-006",
        "impl block",
        "Declarations",
        "struct P { x: Int; } impl P { fn get() -> Int { return self.x; } } let p = P { x: 5; }; print(p.get());",
        &["5"],
    ),
    // Statements and control flow
    runs(
        "LC-010",
        "if / else",
        "Statements",
        "if 1 < 2 { print(\"yes\"); } else { print(\"no\"); }",
        &["yes"],
    ),
    runs(
        "LC-011",
        "while loop",
        "Statements",
        "let mut i = 0; while i < 3 { i = i + 1; } print(i);",
        &["3"],
    ),
    runs(
        "LC-012",
        "for over an array",
        "Statements",
        "for v in [1, 2, 3] { print(v); }",
        &["1", "2", "3"],
    ),
    runs(
        "LC-013",
        "for over an integer range",
        "Statements",
        "for i in 3 { print(i); }",
        &["0", "1", "2"],
    ),
    runs(
        "LC-014",
        "break and continue",
        "Statements",
        "let mut i = 0; while true { i = i + 1; if i == 2 { continue; } if i == 4 { break; } } print(i);",
        &["4"],
    ),
    runs(
        "LC-015",
        "try / catch",
        "Statements",
        "try { throw \"boom\"; } catch e { print(e); }",
        &["boom"],
    ),
    runs(
        "LC-016",
        "match with a binding pattern",
        "Statements",
        "let n = 5; match n { case x => print(x); }",
        &["5"],
    ),
    // Expressions
    runs(
        "LC-020",
        "scalar literals",
        "Expressions",
        "print(1); print(1.5); print(true); print(\"s\");",
        &["1", "1.5", "true", "s"],
    ),
    runs(
        "LC-022",
        "array literal and index read",
        "Expressions",
        "let a = [1, 2, 3]; print(a[1]);",
        &["2"],
    ),
    runs(
        "LC-023",
        "map literal",
        "Expressions",
        "import std.collections; let m = { \"a\": 1 }; print(collections.get(m, \"a\"));",
        &["1"],
    ),
    // Known JavaScript divergence (WS-01): the conditional result variable is
    // emitted with `let` inside the `if` branch, so the `else` assignment and
    // the later read are out of scope -> ReferenceError -> empty stdout.
    Row {
        id: "LC-024",
        construct: "conditional expression",
        area: "Expressions",
        check: Check::Runs {
            source: "print(true ? 1 : 2);",
            output: &["1"],
        },
        js: Backend::KnownDivergence,
        wasm: Backend::NotDeclared,
        native: Backend::NotDeclared,
    },
    runs(
        "LC-025",
        "closure literal",
        "Expressions",
        "let f = fn(n: Int) -> Int { return n + 1; }; print(f(1));",
        &["2"],
    ),
    // Operators
    Row {
        id: "LC-030",
        construct: "arithmetic precedence",
        area: "Operators",
        check: Check::Runs {
            source: "print(2 + 3 * 4);",
            output: &["14"],
        },
        js: Backend::Run,
        wasm: Backend::Compile,
        native: Backend::Compile,
    },
    runs(
        "LC-031",
        "comparison operators",
        "Operators",
        "print(1 < 2); print(2 == 2);",
        &["true", "true"],
    ),
    runs(
        "LC-032",
        "boolean operators",
        "Operators",
        "print(true and false); print(not false);",
        &["false", "true"],
    ),
    runs(
        "LC-033",
        "string concatenation",
        "Operators",
        "print(\"a\" + \"b\");",
        &["ab"],
    ),
    runs(
        "LC-034",
        "compound assignment",
        "Operators",
        "let mut x = 1; x += 2; print(x);",
        &["3"],
    ),
    // Types
    runs(
        "LC-040",
        "annotated scalar types",
        "Types",
        "let a: Int = 1; let b: String = \"s\"; let c: Bool = true; print(a); print(b); print(c);",
        &["1", "s", "true"],
    ),
    runs(
        "LC-041",
        "array type annotation",
        "Types",
        "let a: Array<Int> = [1]; print(a[0]);",
        &["1"],
    ),
    // Modules and the standard library
    runs(
        "LC-050",
        "std.math",
        "Modules",
        "import std.math; print(math.sqrt(16.0));",
        &["4"],
    ),
    runs(
        "LC-051",
        "std.strings",
        "Modules",
        "import std.strings; print(strings.parse_int(\"42\"));",
        &["42"],
    ),
    // Refusals and diagnostics (deferrals locked by the conformance matrix)
    refuses(
        "LC-042",
        "unknown type Char",
        "Types",
        "let c: Char = 1;",
        "NXL2004",
    ),
    runtime_diagnostic(
        "LC-072",
        "division by zero",
        "Operators",
        "print(1 / 0);",
        "NXL9001",
    ),
    refuses(
        "LC-052",
        "unknown stdlib function",
        "Modules",
        "import std.math; print(math.nope(1));",
        "NXL2002",
    ),
    // All four backends participate in this row: VM and JavaScript execute it,
    // WASM and Native compile it (their execution is covered by their suites).
    Row {
        id: "LC-054",
        construct: "cross-backend scalar arithmetic",
        area: "Backends",
        check: Check::Runs {
            source: "print(6 * 7);",
            output: &["42"],
        },
        js: Backend::Run,
        wasm: Backend::Compile,
        native: Backend::Compile,
    },
    backend_refuses(
        "LC-053",
        "VM-only std.http rejected by JS and native backends",
        "Backends",
        "import std.http; print(std.http.get(\"http://example.com\").status);",
        "NXL2007",
    ),
    refuses(
        "LC-060",
        "match expression",
        "Expressions",
        "let x = match 1 { case _ => 1; };",
        "NXL2007",
    ),
    refuses("LC-061", "tuple literal", "Expressions", "let t = (1, 2);", "NXL2007"),
    refuses("LC-062", "bitwise and", "Operators", "print(1 & 2);", "NXL2001"),
    refuses("LC-063", "in operator", "Operators", "print(1 in [1]);", "NXL2001"),
    refuses("LC-064", "character literal", "Expressions", "let c = 'a';", "NXL2007"),
    refuses("LC-065", "null literal", "Expressions", "let n = null;", "NXL2007"),
    refuses(
        "LC-066",
        "yield",
        "Statements",
        "fn f() { yield 1; }",
        "NXL2007",
    ),
    refuses("LC-067", "unsafe block", "Statements", "unsafe { }", "NXL2007"),
    refuses(
        "LC-068",
        "safe navigation operator",
        "Expressions",
        "struct P { x: Int; } let p = P { x: 1; }; print(p?.x);",
        "NXL2007",
    ),
    refuses(
        "LC-069",
        "new expression",
        "Expressions",
        "class C {} let c = new C();",
        "NXL2007",
    ),
    refuses("LC-070", "set literal", "Expressions", "let s = { 1, 2 };", "NXL2007"),
    refuses(
        "LC-071",
        "redeclaration in the same scope",
        "Declarations",
        "let x = 1; let x = 2;",
        "NXL2005",
    ),
];

fn row_source(row: &Row) -> &'static str {
    match &row.check {
        Check::Runs { source, .. }
        | Check::LoweringRefused { source, .. }
        | Check::RuntimeDiagnostic { source, .. }
        | Check::BackendRefused { source, .. } => source,
    }
}

#[test]
fn every_row_matches_its_declared_outcome_on_the_vm() {
    let mut checked = 0;
    for row in ROWS {
        match &row.check {
            Check::Runs { source, output } => {
                let module =
                    compile_to_nir(&SourceFile::new(row.id, *source)).unwrap_or_else(|d| {
                        panic!(
                            "{} ({}) should lower: {} {}",
                            row.id, row.construct, d.code, d.message
                        )
                    });
                let result = vm::execute(&module).unwrap_or_else(|d| {
                    panic!("{} ({}) should run: {}", row.id, row.construct, d.message)
                });
                assert_eq!(
                    result.output, *output,
                    "{} ({}) produced the wrong output",
                    row.id, row.construct
                );
            }
            Check::LoweringRefused { source, code } => {
                let diagnostic = compile_to_nir(&SourceFile::new(row.id, *source))
                    .err()
                    .unwrap_or_else(|| panic!("{} ({}) should be refused", row.id, row.construct));
                assert_eq!(
                    diagnostic.code, *code,
                    "{} ({}) was refused with the wrong code: {}",
                    row.id, row.construct, diagnostic.message
                );
            }
            Check::RuntimeDiagnostic { source, code } => {
                let module =
                    compile_to_nir(&SourceFile::new(row.id, *source)).unwrap_or_else(|d| {
                        panic!("{} ({}) should lower: {}", row.id, row.construct, d.message)
                    });
                let diagnostic = vm::execute(&module).err().unwrap_or_else(|| {
                    panic!("{} ({}) should fail at runtime", row.id, row.construct)
                });
                assert_eq!(
                    diagnostic.code, *code,
                    "{} ({}) failed with the wrong runtime diagnostic: {}",
                    row.id, row.construct, diagnostic.message
                );
            }
            Check::BackendRefused { source, .. } => {
                compile_to_nir(&SourceFile::new(row.id, *source)).unwrap_or_else(|d| {
                    panic!(
                        "{} ({}) should lower for the VM: {} {}",
                        row.id, row.construct, d.code, d.message
                    )
                });
            }
        }
        checked += 1;
    }
    assert_eq!(checked, ROWS.len());
}

#[test]
fn javascript_rows_agree_with_the_vm() {
    if !Runtime::node_available() {
        eprintln!("node is not available; JavaScript execution rows were not executed");
        return;
    }
    for row in ROWS
        .iter()
        .filter(|row| matches!(row.js, Backend::Run | Backend::KnownDivergence))
    {
        let Check::Runs { source, output } = &row.check else {
            panic!(
                "{}: only running rows may declare JavaScript support",
                row.id
            );
        };
        let (id, construct) = (row.id, row.construct);
        let module = compile_to_nir(&SourceFile::new(id, *source)).unwrap();
        let result = runtime::run_module(&module).unwrap_or_else(|d| {
            panic!("{id} ({construct}) should run on JavaScript: {}", d.message)
        });
        let lines: Vec<&str> = result.stdout.lines().collect();
        match row.js {
            Backend::Run => assert_eq!(
                lines, *output,
                "{id} ({construct}) differs between VM and JavaScript"
            ),
            // Locked known failure: it must still diverge. If it starts
            // agreeing the row is promoted to `run`; a different breakage
            // fails here too.
            _ => {
                assert_ne!(
                    lines, *output,
                    "{id} ({construct}) now agrees between VM and JavaScript - promote it to `run`"
                );
                eprintln!(
                    "known JavaScript divergence {id} ({construct}): VM {output:?}, JavaScript {lines:?} (node exit {})",
                    result.exit_code
                );
            }
        }
    }
}

#[test]
fn wasm_and_native_rows_compile_where_declared() {
    for row in ROWS {
        let source = SourceFile::new(row.id, row_source(row));
        if row.wasm == Backend::Compile {
            wasm_backend::compile_wasm(&source).unwrap_or_else(|d| {
                panic!(
                    "{} ({}) should compile to WASM: {}",
                    row.id, row.construct, d.message
                )
            });
        }
        if row.native == Backend::Compile {
            backend::compile_native(&source).unwrap_or_else(|d| {
                panic!(
                    "{} ({}) should compile natively: {}",
                    row.id, row.construct, d.message
                )
            });
        }
    }
}

#[test]
fn backend_refusal_rows_match_documented_diagnostics() {
    let mut checked = 0;
    for row in ROWS {
        let Check::BackendRefused { source, code } = &row.check else {
            continue;
        };
        let source = SourceFile::new(row.id, *source);
        let (id, construct) = (row.id, row.construct);
        if row.js == Backend::Refused {
            let diagnostic = backend::compile_js(&source)
                .err()
                .unwrap_or_else(|| panic!("{id} ({construct}) should be refused by JavaScript"));
            assert_eq!(
                diagnostic.code, *code,
                "{id} ({construct}) was refused by JavaScript with the wrong code: {}",
                diagnostic.message
            );
            checked += 1;
        }
        if row.wasm == Backend::Refused {
            let diagnostic = wasm_backend::compile_wasm(&source)
                .err()
                .unwrap_or_else(|| panic!("{id} ({construct}) should be refused by WASM"));
            assert_eq!(
                diagnostic.code, *code,
                "{id} ({construct}) was refused by WASM with the wrong code: {}",
                diagnostic.message
            );
            checked += 1;
        }
        if row.native == Backend::Refused {
            let diagnostic = backend::compile_native(&source)
                .err()
                .unwrap_or_else(|| panic!("{id} ({construct}) should be refused by Native"));
            assert_eq!(
                diagnostic.code, *code,
                "{id} ({construct}) was refused by Native with the wrong code: {}",
                diagnostic.message
            );
            checked += 1;
        }
    }
    assert!(
        checked > 0,
        "backend refusal declarations must be executable"
    );
}

/// IDs documented in the prose matrix appendix, mapped to (construct, area).
fn documented_conformance_ids() -> BTreeMap<String, (String, String)> {
    include_str!("../../specifications/language-conformance.md")
        .lines()
        .filter(|line| line.trim_start().starts_with("| LC-"))
        .map(|line| {
            let cells: Vec<&str> = line
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            (
                cells[0].to_owned(),
                (cells[1].to_owned(), cells[2].to_owned()),
            )
        })
        .collect()
}

/// Capability-matrix rows: ID -> (VM, JavaScript, WebAssembly, Native).
fn documented_capabilities() -> BTreeMap<String, [String; 4]> {
    let mut rows = BTreeMap::new();
    for line in include_str!("../../specifications/backend-capability-matrix.md")
        .lines()
        .filter(|line| line.trim_start().starts_with("| LC-"))
    {
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        rows.insert(
            cells[0].to_owned(),
            [
                cells[2].to_owned(),
                cells[3].to_owned(),
                cells[4].to_owned(),
                cells[5].to_owned(),
            ],
        );
    }
    rows
}

/// The coverage gate shared by the real test and its negative self-tests.
fn assert_docs_match(
    rows: &[Row],
    conformance: &BTreeMap<String, (String, String)>,
    capabilities: &BTreeMap<String, [String; 4]>,
) {
    assert_eq!(
        conformance.len(),
        rows.len(),
        "specifications/language-conformance.md must list exactly the harness rows"
    );
    for row in rows {
        let entry = conformance
            .get(row.id)
            .unwrap_or_else(|| panic!("{} missing from language-conformance.md", row.id));
        assert_eq!(
            entry,
            &(row.construct.to_owned(), row.area.to_owned()),
            "{}: language-conformance.md disagrees with the harness",
            row.id
        );
    }

    assert_eq!(
        capabilities.len(),
        rows.len(),
        "each row must appear exactly once in backend-capability-matrix.md"
    );
    for row in rows {
        let declared = capabilities
            .get(row.id)
            .unwrap_or_else(|| panic!("{} missing from backend-capability-matrix.md", row.id));
        let expected = [
            "run".to_owned(),
            row.js.as_str().to_owned(),
            row.wasm.as_str().to_owned(),
            row.native.as_str().to_owned(),
        ];
        assert_eq!(
            declared, &expected,
            "{}: backend-capability-matrix.md disagrees with the harness",
            row.id
        );
    }
}

#[test]
fn the_documented_matrices_match_this_harness() {
    assert_docs_match(
        ROWS,
        &documented_conformance_ids(),
        &documented_capabilities(),
    );
}

// The gate itself is tested: a missing row or a mismatched document must fail.
#[test]
#[should_panic(expected = "must list exactly the harness rows")]
fn doc_gate_rejects_a_missing_row() {
    assert_docs_match(
        &ROWS[..ROWS.len() - 1],
        &documented_conformance_ids(),
        &documented_capabilities(),
    );
}

#[test]
#[should_panic(expected = "language-conformance.md disagrees with the harness")]
fn doc_gate_rejects_a_mismatched_construct() {
    let mut conformance = documented_conformance_ids();
    conformance.insert(
        ROWS[0].id.to_owned(),
        ("wrong".to_owned(), "Types".to_owned()),
    );
    assert_docs_match(ROWS, &conformance, &documented_capabilities());
}

#[test]
#[should_panic(expected = "each row must appear exactly once in backend-capability-matrix.md")]
fn doc_gate_rejects_a_missing_capability_row() {
    let mut capabilities = documented_capabilities();
    capabilities.remove(ROWS[0].id);
    assert_docs_match(ROWS, &documented_conformance_ids(), &capabilities);
}

#[test]
#[should_panic(expected = "backend-capability-matrix.md disagrees with the harness")]
fn doc_gate_rejects_a_mismatched_capability_status() {
    let mut capabilities = documented_capabilities();
    let mut row = capabilities.get(ROWS[0].id).unwrap().clone();
    row[1] = "n/a".to_owned();
    capabilities.insert(ROWS[0].id.to_owned(), row);
    assert_docs_match(ROWS, &documented_conformance_ids(), &capabilities);
}

#[test]
fn row_ids_are_unique() {
    let mut seen = BTreeSet::new();
    for row in ROWS {
        assert!(seen.insert(row.id), "duplicate conformance id {}", row.id);
    }
}

#[test]
fn every_language_area_has_positive_and_negative_rows() {
    let areas = [
        "Declarations",
        "Statements",
        "Expressions",
        "Operators",
        "Types",
        "Modules",
        "Backends",
    ];
    for area in areas {
        let rows: Vec<_> = ROWS.iter().filter(|row| row.area == area).collect();
        assert!(
            rows.iter()
                .any(|row| matches!(row.check, Check::Runs { .. })),
            "{area} has no positive row"
        );
        assert!(
            rows.iter()
                .any(|row| !matches!(row.check, Check::Runs { .. })),
            "{area} has no negative/diagnostic row"
        );
    }
}
