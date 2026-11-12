# MODULE 3.1 — A6 IMPLEMENTATION REPORT

Module: 3.1 (A6) — Diagnostics and Error Reporting
Source programme: `final_prompt.txt` — PROMPT 07 — A6
Status: IMPLEMENTED AND REGRESSED — STOP for approval before any later module
Date: 2026-11-11
Platform: Windows x64 (Rust 1.99.0 / cargo, Node 24.19.0)

## Summary

Implemented the authorised Module 3.1 scope (**A6**: diagnostics and error
reporting) on top of the accepted Module 3.0 Gate 2, A2, A3, A4 and A5 working
trees.

A6 was treated as an **audit first** module: the existing diagnostic
architecture was read end to end, the defects were reproduced with probe
projects, and only the justified scope was implemented. The compiler was not
refactored for its own sake: the central `Diagnostic` type, the severity
model, the rendering and the `--json` shape were extended in place.

Delivered:

1. **A diagnostic names the file it was raised in**, with an exact line and
   column — across modules and imports.
2. **The human-readable form** carries the position and the source excerpt
   after the stable bare line.
3. **Related locations**: a "did you mean" suggestion points at the
   declaration it means.
4. **More than one diagnostic where it is safe**: parse errors in different
   files are reported together.
5. **A published code catalogue** with a conformance test that fails when the
   compiler emits a code that is not in it.
6. **Tooling**: the `--json` shape is documented and stable; the language
   server publishes the code, the full range and the related locations.

## Baseline findings (A6 defects found before implementation)

Reproduced with probe projects under `%TEMP%\a6probe`:

- **A diagnostic from an imported module was reported against the wrong
  file.** `src/app/box.nxl` had the type error; the CLI reported
  `src/main.nxl`, line 4, column 2 — the byte offset of the imported
  module's span applied to the entry file's text. The CLI documented this as
  an approximation ("Threading module identity through diagnostics is a
  follow-up").
- **The human-readable output had no location at all.** The CLI printed
  `error[NXL2001]: …` and nothing else; the rendering with the position and
  the excerpt existed in the library but no command used it.
- **The diagnostic carried no file identity**, so the first defect could not
  be fixed without one.
- **A type annotation in a binding was located at the whole binding.** The
  caret underlined `let x: Widgett = 1;` instead of the annotation.
- **The lowering's own "unknown type" diagnostic had no suggestion.** The
  HIR's diagnostic for a function signature offers "did you mean …?", but a
  misspelled type in a binding or an object literal did not.
- **The language server published no code and no range end**, so an editor
  could not show which diagnostic it was.
- **The diagnostic codes were not published.** 77 codes were in use with no
  catalogue and no category.

Baseline test state: every suite green except the two known environment-only
`ffi_tests` failures (`guest_error_propagates`, `python_bridge_calls_functions`
need `python`, which is not installed on this host).

## Implemented changes

`compiler/src/diagnostic.rs` (the central representation):

- `Diagnostic` gains `file: Option<String>` — the file the diagnostic was
  raised in — and `notes: Vec<DiagnosticNote>` — the related locations.
- `DiagnosticNote` carries a message and, optionally, a file and a span; a
  note in the diagnostic's own file is located in it, a note in another file
  names that file.
- `with_file` and `with_note` builders; the severity model (`Error`,
  `Warning`, `Note`, `Hint`) is unchanged and documented.
- The rendering shows the notes under the diagnostic.

`compiler/src/project.rs`:

- The file is attached where a diagnostic leaves the file it was raised in:
  parsing (`load_module`), HIR analysis (`compile_modules`) and lowering
  (`lower_project_files`).
- A file that does not parse is recorded and skipped, so the other files of
  the project still report their own errors: **parse errors in different files
  are independent and are reported together**. `load_project_collecting` and
  `compile_project_collecting` expose them; the existing single-error APIs
  keep their behaviour.

`compiler/src/nir.rs`:

- The lowering's own "unknown type" diagnostic now offers the same "did you
  mean …?" suggestion the HIR offers, and carries a related location when the
  suggested declaration is in the same file.
- A diagnostic about a returned value points at the value, not at the whole
  `return` statement.

`compiler/src/hir.rs`:

- The HIR records where the types of a file are declared, so a suggestion can
  point at the declaration it means.

`compiler/src/ast.rs` and `compiler/src/parser.rs`:

- A binding's type annotation and a function's return type are recorded with
  their own span, so a diagnostic about the type points at the annotation.
  (Additive: the AST gains `annotation_span` on `Statement::Let` and
  `return_type_span` on `Function`.)

`compiler/src/cli.rs` and `compiler/src/main.rs`:

- A diagnostic is resolved against the file it names, so the reported file,
  line, column and excerpt are exact.
- The human-readable output keeps the stable bare line and continues with the
  position and the excerpt; further diagnostics follow the primary one.
- The `--json` shape gains two additive keys, `notes` and `rendered`; the
  documented keys keep their meaning.
- `check` reports every independent diagnostic the project produced.

`compiler/src/nls.rs`:

- The language server publishes the diagnostic's code, the full range (the
  annotation, not a point) and the related locations.

`docs/26-diagnostics.md` (new): the diagnostic contract and the catalogue of
every code, with the categories (lexical, syntax, semantic, verification,
runtime, tooling).

## Documented change to an established diagnostic

One accepted baseline assertion changed, with the change documented and
tested:

- `cli_check_error_resolves_file_line_column` in `compiler_tests.rs` pinned
  the *column* of an unknown type in a binding to `1` — the start of the
  whole binding. The diagnostic now points at the annotation itself
  (column `8`). The behaviour change is a strictly more precise location, it
  is covered by the new A6 suite, and the assertion was updated with a
  comment naming the change.

No code, message or severity was changed.

## Regression evidence

- New A6 suite `compiler/tests/module_3_1_a6_tests.rs`: **17/17 passed**.
- Preserved suites: Module 3.0 Gate 2 **25/25**, A2 **15/15**, A3 **19/19**,
  A4 **28/28**, A5 **30/30**. `generics_tests` 46, `language_frontend_tests`
  129, `compiler_tests` 351, `nls_tests` green, `ownership_tests` 48.
- Full workspace suite: **42 suites green**; the only failing target is
  `ffi_tests` with the two known environment-only failures
  (`guest_error_propagates`, `python_bridge_calls_functions` need `python`) —
  environment-dependent, unrelated to A6, and unchanged from the accepted
  baseline.
- `cargo fmt --all -- --check`: exit 0. `cargo build --bin nxlc`: exit 0.
  `cargo clippy --workspace --all-targets`: exit 0 (pre-existing `cli.rs`
  warnings only; no warning in the files changed for A6).
- The conformance suite checks the catalogue against the compiler's own
  sources: a code that the compiler can emit but that is not catalogued
  fails the suite.

## Preserved state

- No Git staging, committing, pushing or history operations performed. HEAD is
  still `cacef4e58da4246ee0f9cc2aa79bf50b792d8b06` on `main`; no stashes.
- `final_prompt.txt` SHA-256 unchanged (`D61FB5FE…`).
- `compiler/tests/module_3_0_gate2_tests.rs` hash unchanged (`337A515C…`).
- `compiler/src/vm.rs` hash unchanged (`BC015052…`).
- Accepted Module 3.0, A2, A3, A4 and A5 working-tree changes remain in the
  tree, uncommitted.
- The A3 generic strategy (type erasure with signature instantiation) and the
  A4 static-check rules are unchanged.

## Known limitations / unresolved risks

- `python` is not installed in the host environment (pre-existing; blocks two
  ffi tests only).
- The compiler still reports **one** diagnostic for a *semantic* error: once a
  file fails to lower, the rest of the project cannot be checked reliably, so
  reporting more would risk misleading cascades. Parse errors in different
  files are reported together.
- Inside one file the parser still stops at the first syntax error; recovering
  and continuing would need a different parser structure.
- A type annotation in a *field* or a *parameter* is located at the whole
  field or parameter (`v: Int`), because those are recorded as one span.
- The severity model has four levels, but the compiler only produces errors;
  no warning is emitted anywhere yet.
- The catalogue documents the tooling codes (`NXL1xxxx`) by range; the
  language-facing codes are listed one by one.
- A related location is only attached when the declaration is in the same
  file; a declaration in another module is named in the help instead.

## Next step

MODULE 3.1 (A6) COMPLETE — STOP for approval before starting A7 (Language
Specification Conformance) or any later item.

## Acceptance

The PROMPT 07 scope is implemented on the existing architecture: one central
diagnostic representation, stable codes with a published catalogue, exact
source locations across modules, actionable suggestions with related
locations, independent diagnostics reported together, a documented and stable
machine-readable shape, and regressions for every modified category.
