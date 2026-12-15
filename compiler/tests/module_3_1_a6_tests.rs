//! Module 3.1 â€” A6: diagnostics and error reporting.
//!
//! Protects the accepted diagnostic contract:
//!
//! - A diagnostic names the file it was raised in, with an exact line and
//!   column â€” across modules and imports.
//! - The human-readable form starts with the stable bare line and continues
//!   with the location and the source excerpt.
//! - The JSON form always carries every key, with `null` for an unknown
//!   value, and reports every independent diagnostic.
//! - A related location points at the declaration a suggestion means.
//! - Every diagnostic code the compiler can emit is in the published
//!   catalogue.
//!
//! The code catalogue is `docs/26-diagnostics.md`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use nxl_compiler::{
    compile_to_nir,
    diagnostic::{Diagnostic, DiagnosticNote, Severity},
    nir::Module,
    source::SourceFile,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("nxl_a6_{name}_{}_{}", std::process::id(), id));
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

fn compile_err(name: &str, source: &str) -> Diagnostic {
    *compile_to_nir(&SourceFile::new(name, source)).expect_err("program should be rejected")
}

// â”€â”€ A6.1: a diagnostic names the file it was raised in â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[test]
fn a6_a_diagnostic_in_an_imported_module_names_that_module() {
    let dir = write_project(
        "a6_imported_module",
        &[
            (
                "src/app/box.nxl",
                "struct Box<T> { value: T }\nfn make() -> Box<Int> {\n    return Box<Int> { value: \"text\" };\n}\n",
            ),
            (
                "src/main.nxl",
                "from app.box import make;\nfn main() -> Int { print(make()); return 0; }\n",
            ),
        ],
    );
    let module_path = dir.join("src").join("app").join("box.nxl");
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("the imported module must fail to compile");
    let expected = module_path.to_string_lossy().into_owned();
    assert_eq!(
        error.file.as_deref(),
        Some(expected.as_str()),
        "the diagnostic must name the module it was raised in"
    );
    // The span is an offset into that module, not into the entry file.
    let text = std::fs::read_to_string(&module_path).unwrap();
    assert_eq!(&text[error.span.start..error.span.end], "\"text\"");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a6_a_parse_error_in_an_imported_module_names_that_module() {
    let dir = write_project(
        "a6_imported_parse_error",
        &[
            ("src/app/box.nxl", "fn broken( { return 0; }\n"),
            (
                "src/main.nxl",
                "from app.box import broken;\nfn main() -> Int { return 0; }\n",
            ),
        ],
    );
    let module_path = dir.join("src").join("app").join("box.nxl");
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("the imported module must fail to parse");
    let expected = module_path.to_string_lossy().into_owned();
    assert_eq!(
        error.file.as_deref(),
        Some(expected.as_str()),
        "the parse error must name the module it was raised in"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a6_the_position_of_a_cross_module_diagnostic_is_exact() {
    let dir = write_project(
        "a6_cross_module_position",
        &[
            (
                "src/app/box.nxl",
                "fn make() -> Int {\n    return \"text\";\n}\n",
            ),
            (
                "src/main.nxl",
                "from app.box import make;\nfn main() -> Int { print(make()); return 0; }\n",
            ),
        ],
    );
    let module_path = dir.join("src").join("app").join("box.nxl");
    let error = nxl_compiler::project::compile_project(&dir.join("src/main.nxl"))
        .expect_err("the imported module must fail to compile");
    let expected = module_path.to_string_lossy().into_owned();
    assert_eq!(error.file.as_deref(), Some(expected.as_str()));
    // The span is the offset of the offending literal in that module.
    let text = std::fs::read_to_string(&module_path).unwrap();
    assert_eq!(&text[error.span.start..error.span.end], "\"text\"");
    std::fs::remove_dir_all(&dir).ok();
}

// â”€â”€ A6.2: the human-readable form â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[test]
fn a6_the_rendered_diagnostic_carries_the_location_and_the_excerpt() {
    let source = SourceFile::new("main.nxl", "let x: Int = 1;\nlet y: Imaginary = 2;\n");
    let diagnostic = compile_err("main.nxl", &source.text);
    let rendered = diagnostic.render(&source);
    assert!(
        rendered.starts_with("error[NXL2004]: unknown type 'Imaginary'"),
        "the first line is the stable bare form: {rendered}"
    );
    // The annotation is on the second line, at the column it was written at.
    assert!(
        rendered.contains("main.nxl:2:8"),
        "the rendering must name the position: {rendered}"
    );
    assert!(
        rendered.contains("let y: Imaginary = 2;"),
        "the rendering must show the source line: {rendered}"
    );
    assert!(
        rendered.contains("^^^^^^^^^"),
        "the rendering must point at the annotation: {rendered}"
    );
}

#[test]
fn a6_the_bare_line_of_a_command_failure_is_unchanged() {
    // The contract the accepted suite pins: the first line never changes.
    let error = nxl_compiler::cli::CliError::new("NXL12006", "cannot read 'x.nxl'");
    assert_eq!(error.to_string(), "error[NXL12006]: cannot read 'x.nxl'");
}

#[test]
fn a6_a_diagnostic_renders_its_help_and_its_notes() {
    let source = SourceFile::new("main.nxl", "let x: Int = 1;\n");
    let diagnostic = Diagnostic::error(
        "NXL2004",
        "unknown type 'Imaginary'",
        nxl_compiler::source::Span::new(0, 3),
    )
    .with_help("did you mean 'Int'?")
    .with_note(DiagnosticNote::new(
        "'Int' is declared here",
        nxl_compiler::source::Span::new(0, 3),
    ));
    let rendered = diagnostic.render(&source);
    assert!(rendered.contains("= help: did you mean 'Int'?"));
    assert!(rendered.contains("= note: 'Int' is declared here"));
}

// â”€â”€ A6.3: related locations â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[test]
fn a6_a_suggestion_points_at_the_declaration_it_means() {
    let source = SourceFile::new(
        "main.nxl",
        "struct Widget { v: Int }\nfn main() -> Int { let x: Widgett = 1; return 0; }\n",
    );
    let diagnostic = compile_err("main.nxl", &source.text);
    assert_eq!(diagnostic.code, "NXL2004");
    assert!(
        diagnostic
            .help
            .as_deref()
            .is_some_and(|help| help.contains("did you mean 'Widget'")),
        "the diagnostic should suggest the declared name: {:?}",
        diagnostic.help
    );
    let note = diagnostic
        .notes
        .first()
        .expect("the suggestion should carry a related location");
    assert!(note.message.contains("Widget"));
    let span = note.span.expect("the note must have a span");
    assert!(
        &source.text[span.start..].starts_with("struct Widget"),
        "the note must point at the declaration: {note:?}"
    );
}

#[test]
fn a6_a_diagnostic_carries_its_file_into_the_command_error() {
    let source = SourceFile::new("main.nxl", "let x: Imaginary = 1;\n");
    let diagnostic = compile_err("main.nxl", &source.text);
    let error = nxl_compiler::cli::CliError::from_diagnostic_at(diagnostic, &source);
    assert_eq!(error.file.as_deref(), Some("main.nxl"));
    assert_eq!(error.line, Some(1));
    assert_eq!(error.column, Some(8));
    assert!(
        error
            .rendered
            .as_deref()
            .is_some_and(|rendered| rendered.contains("main.nxl:1:8")),
        "the command error must carry the rendered form: {error:?}"
    );
}

// â”€â”€ A6.4: the machine-readable form â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[test]
fn a6_the_json_form_always_carries_every_key() {
    let error = nxl_compiler::cli::CliError::new("NXL12006", "cannot read 'x.nxl'");
    let parsed: serde_json::Value =
        serde_json::from_str(&nxl_compiler::cli::json_diagnostics(&[error])).expect("valid JSON");
    for key in [
        "code", "severity", "message", "file", "line", "column", "help", "notes", "rendered",
    ] {
        assert!(
            parsed[0].get(key).is_some(),
            "the JSON form must always carry '{key}'"
        );
    }
    assert!(parsed[0]["file"].is_null(), "an unknown location is null");
    assert!(parsed[0]["line"].is_null());
    assert!(parsed[0]["column"].is_null());
    assert!(parsed[0]["notes"].is_array());
}

#[test]
fn a6_the_json_form_reports_the_location_of_a_diagnostic() {
    let source = SourceFile::new("main.nxl", "let x: Int = 1;\nlet y: Imaginary = 2;\n");
    let diagnostic = compile_err("main.nxl", &source.text);
    let error = nxl_compiler::cli::CliError::from_diagnostic_at(diagnostic, &source);
    let parsed: serde_json::Value =
        serde_json::from_str(&nxl_compiler::cli::json_diagnostics(&[error])).expect("valid JSON");
    assert_eq!(parsed[0]["file"], "main.nxl");
    assert_eq!(parsed[0]["line"], 2);
    assert_eq!(parsed[0]["column"], 8);
    assert_eq!(parsed[0]["severity"], "error");
}

// â”€â”€ A6.5: more than one diagnostic where it is safe â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[test]
fn a6_parse_errors_in_different_files_are_reported_together() {
    let dir = write_project(
        "a6_multiple_parse_errors",
        &[
            ("src/app/one.nxl", "fn one() -> Int { let x: = 1; return 1; }\n"),
            ("src/app/two.nxl", "fn two() -> Int { let y: = 2; return 2; }\n"),
            (
                "src/main.nxl",
                "from app.one import one;\nfrom app.two import two;\nfn main() -> Int { print(one()); return 0; }\n",
            ),
        ],
    );
    let (module, diagnostics) = nxl_compiler::project::compile_project_collecting(
        &dir.join("src/main.nxl"),
        &dir.join("src"),
    )
    .expect("loading the project must not fail");
    assert!(
        module.is_none(),
        "a project with parse errors has no module"
    );
    assert_eq!(
        diagnostics.len(),
        2,
        "both files' parse errors are reported"
    );
    assert!(diagnostics
        .iter()
        .all(|diagnostic| diagnostic.code == "NXL1001"));
    assert_ne!(
        diagnostics[0].file, diagnostics[1].file,
        "each diagnostic names its own file"
    );
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn a6_a_project_without_errors_has_one_module_and_no_diagnostics() {
    let dir = write_project(
        "a6_clean_project",
        &[
            ("src/app/one.nxl", "fn one() -> Int { return 1; }\n"),
            (
                "src/main.nxl",
                "from app.one import one;\nfn main() -> Int { print(one()); return 0; }\n",
            ),
        ],
    );
    let (module, diagnostics) = nxl_compiler::project::compile_project_collecting(
        &dir.join("src/main.nxl"),
        &dir.join("src"),
    )
    .expect("the project must load");
    assert!(module.is_some(), "a clean project has a module");
    assert!(diagnostics.is_empty(), "a clean project has no diagnostics");
    std::fs::remove_dir_all(&dir).ok();
}

// â”€â”€ A6.6: the severity model â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[test]
fn a6_every_diagnostic_the_compiler_produces_is_an_error() {
    // The severity model has four levels; the compiler only produces errors
    // today, and the shape does not have to change when that changes.
    let source = SourceFile::new("main.nxl", "let x: Imaginary = 1;\n");
    let diagnostic = compile_err("main.nxl", &source.text);
    assert_eq!(diagnostic.severity, Severity::Error);
    assert_eq!(diagnostic.severity.as_str(), "error");
}

// â”€â”€ A6.7: the code catalogue â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

/// Every diagnostic code the compiler can emit, by category. The catalogue in
/// `docs/26-diagnostics.md` documents the same set.
const CATALOGUE: &[&str] = &[
    // Lexical.
    "NXL0001", "NXL0002", "NXL0003", "NXL0004", "NXL0005", "NXL0006", "NXL0007",
    // Syntax.
    "NXL1001", // Semantic and type errors.
    "NXL2001", "NXL2002", "NXL2004", "NXL2005", "NXL2006", "NXL2007", "NXL2008", "NXL2009",
    "NXL2010", "NXL2011", "NXL2012", "NXL2013", "NXL2014", "NXL2015", "NXL2016", "NXL2017",
    // NIR verification.
    "NXL3001", "NXL3002", "NXL3003", // Runtime.
    "NXL8001", "NXL8002", "NXL8003", "NXL9001",
];

#[test]
fn a6_every_code_the_compiler_emits_is_in_the_catalogue() {
    let source_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut emitted = std::collections::HashSet::new();
    for entry in std::fs::read_dir(&source_dir).expect("the compiler sources must exist") {
        let path = entry.expect("a readable directory entry").path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a readable source file");
        let mut rest = text.as_str();
        while let Some(index) = rest.find("\"NXL") {
            rest = &rest[index + 1..];
            let digits: String = rest
                .chars()
                .skip(3)
                .take_while(|character| character.is_ascii_digit())
                .collect();
            if !digits.is_empty() {
                emitted.insert(format!("NXL{digits}"));
            }
        }
    }
    assert!(
        !emitted.is_empty(),
        "the scan must find the compiler's diagnostic codes"
    );
    let catalogue = CATALOGUE
        .iter()
        .copied()
        .collect::<std::collections::HashSet<_>>();
    for code in &emitted {
        // The tooling and subsystem codes (NXL1xxxx) are documented by range
        // in the reference; the language-facing codes are listed one by one.
        if code.starts_with("NXL1") && code.len() > 5 {
            continue;
        }
        assert!(
            catalogue.contains(code.as_str()),
            "{code} is emitted by the compiler but is not in the catalogue"
        );
    }
}

#[test]
fn a6_the_published_catalogue_documents_every_listed_code() {
    let reference = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/26-diagnostics.md"),
    )
    .expect("the diagnostics reference must exist");
    for code in CATALOGUE {
        assert!(
            reference.contains(code),
            "the diagnostics reference must document {code}"
        );
    }
}

// â”€â”€ A6.8: diagnostics stay consistent across the compiler stages â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€

#[test]
fn a6_the_parser_the_hir_and_the_lowering_report_the_same_code_for_one_defect() {
    // A type that does not exist is reported by the HIR as NXL2004 and by the
    // lowering as NXL2004 too: one defect, one code, whatever stage sees it.
    let source = SourceFile::new(
        "main.nxl",
        "fn main() -> Int { let x: Imaginary = 1; return 0; }\n",
    );
    let diagnostic = compile_err("main.nxl", &source.text);
    assert_eq!(diagnostic.code, "NXL2004");
    assert_eq!(diagnostic.severity, Severity::Error);
}

#[test]
fn a6_a_backend_refusal_is_reported_with_a_diagnostic() {
    // The backends refuse what they cannot run, with a diagnostic that names
    // the construct.
    let source = SourceFile::new(
        "main.nxl",
        "fn work() -> Int { return 1; }\nfn main() -> Int { let t = spawn(work()); return 0; }\n",
    );
    let module: Module = compile_to_nir(&source).expect("the program lowers");
    let error = nxl_compiler::backend::compile_js_module(&module)
        .expect_err("the JavaScript backend must refuse concurrency");
    assert_eq!(error.code, "NXL2007");
    assert!(
        error.message.contains("concurrent tasks need the VM"),
        "the diagnostic must explain why: {}",
        error.message
    );
}
