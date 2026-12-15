# Repository-Wide Clippy Remediation — C1 Large Error Remediation Report

**Status:** C1 COMPLETE — PENDING OWNER REVIEW  
**Programme:** Repository-Wide Clippy Remediation  
**Work package:** C1 — `result_large_err` remediation  
**Date:** 2026-11-30  
**Repository:** `C:\xampp\htdocs\nxl`  
**HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c` (unchanged)  
**Branch:** `main`  
**Next action:** stop for owner review; C2 remains unauthorised

> C1 is authorized by the owner instruction `Approved - procced`. No Git mutation was performed. Existing authorised
> uncommitted Phase 2 and Phase 3 work was preserved. A pre-change backup of `compiler/src` and `compiler/tests` was
> stored outside the repository at `C:\Users\mirro\AppData\Local\Temp\opencode\c1_pre_backup`.

---

## 1. Scope and baseline

C1 addresses only Clippy lint `clippy::result_large_err`. The authoritative C0 baseline is
`CLIPPY_REMEDIATION_C0_BASELINE_REPORT.md` and raw inventory
`C:\Users\mirro\AppData\Local\Temp\opencode\c0_inventory.json`.

| Metric | C0 baseline | After C1 |
|---|---:|---:|
| Total Clippy findings | 294 | 16 |
| `result_large_err` findings | 278 | 0 |
| Other lints (deferred to C2) | 16 | 16 |
| Clippy exit code (`cargo clippy --all-targets -- -D warnings`) | 101 | 101 (C2 findings only) |

The 278 baseline `result_large_err` findings decomposed into three error types:

| Error type | Baseline count | Treatment |
|---|---:|---|
| `Diagnostic` (144 bytes) | 202 | Public result signatures migrated to `DiagnosticResult<T> = Result<T, Box<Diagnostic>>`; constructors return boxed diagnostics. |
| `CliError` (224 bytes) | 75 | `CliResult<T>` changed to `Result<T, Box<CliError>>`; command-error constructors return boxed errors. |
| `VmFailure` (contains `Diagnostic`, 144 bytes) | 1 | `Unsupported` and `Runtime` payloads boxed. |

### Root cause

`Diagnostic` is a deliberately rich public value type: code, severity, message, span, help, file and related notes.
`CliError` is similarly rich and includes a rendered diagnostic plus additional errors. Clippy reports the size of the
`Err` variant whenever these values are returned unboxed from a `Result`. Copying these values into every `Ok` path is
unnecessary because diagnostics are produced only on failure. The remediation boxes them at construction and propagates
the boxed error, retaining every field and all rendering behavior.

---

## 2. Changes made

### 2.1 Diagnostic layer — `compiler/src/diagnostic.rs`

- Added `pub type DiagnosticResult<T> = Result<T, Box<Diagnostic>>`.
- `Diagnostic::error(...)` now returns `Box<Self>` instead of `Self`.
- Added internal `pub(crate) fn plain_error(...)` returning the unboxed value for `From` implementations.
- `with_help`, `with_file` and `with_note` now return `Box<Self>` instead of `Self`.

All diagnostic fields and rendering helpers remain unchanged. Chaining and deref-based field access continue to work.

### 2.2 Compiler signatures

Every `Result<_, Diagnostic>` return type in `compiler/src` was migrated to
`crate::diagnostic::DiagnosticResult<_>`. Signature replacements by file:

```text
backend.rs       19    hir.rs        2    project.rs    9    vm.rs         8
cli.rs            1    lexer.rs      6    runtime.rs    6    wasm_backend.rs 34
debugger.rs       1    lib.rs        2
dev.rs            1    nir.rs       50
devserver.rs      3    parser.rs    57
```

The four larger C0 line references not matched by the signature parser were closure-inferred cases in `nir.rs` and one
function-pointer parameter in `parser.rs`; all were covered by the surrounding migrated signatures. No test file
contained a `Result<_, Diagnostic>` signature requiring migration.

### 2.3 CLI layer — `compiler/src/cli.rs`, `compiler/src/mobile.rs`

- `pub type CliResult<T>` is now `Result<T, Box<CliError>>`.
- `CliError::new(...)` and `CliError::from_diagnostic_at(...)` now return `Box<CliError>`.
- `json_diagnostics` now accepts `&[Box<CliError>]`.
- Added conversions:
  - `From<Box<Diagnostic>> for CliError`
  - `From<Diagnostic> for Box<CliError>`
  - `From<Box<Diagnostic>> for Box<CliError>`
  - `From<PkgError> for Box<CliError>`
- `err`, `located`, `db_err`, `not_mobile` and `config_err` helpers now return boxed CLI errors.
- Existing human-readable `Display`, JSON field population and rendered diagnostic text are unchanged.

### 2.4 VM layer — `compiler/src/vm.rs`

- `VmFailure::Unsupported(Diagnostic)` → `VmFailure::Unsupported(Box<Diagnostic>)`.
- `VmFailure::Runtime(Diagnostic)` → `VmFailure::Runtime(Box<Diagnostic>)`.
- The typed distinction between "engine cannot compile this module" and "program failed at runtime" is preserved.

### 2.5 Small-error conversions

Added boxed `From` impls so `?` remains ergonomic:

- `From<StdlibError> for Box<Diagnostic>` in `stdlib.rs`
- `From<PkgError> for Box<Diagnostic>` in `pkg.rs`
- `From<ConcurrencyError> for Box<Diagnostic>` in `concurrency.rs`

Their unboxed `From<...> for Diagnostic` impls remain intact.

### 2.6 Test compatibility adjustments

Tests were adjusted only where a public result now yields `Box<Diagnostic>`:

- `compiler_tests.rs`
- `language_frontend_tests.rs`
- `module_3_0_gate2_tests.rs`
- `module_3_1_a4_tests.rs`
- `module_3_1_a5_tests.rs`
- `module_3_1_a6_tests.rs`
- `module_3_1_a7_tests.rs`
- `nir_validation_tests.rs`

These changes dereference boxed errors where an unboxed value is required and update one helper result type to
`DiagnosticResult`. No assertions, test cases or expected outputs were removed or weakened.

### 2.7 Changed-file evidence

Relative to the pre-change backup, C1 touched 27 Rust files (19 source, 8 test):

```text
src/backend.rs +33 -19          src/cli.rs +45 -20         src/concurrency.rs +7 -1
src/debugger.rs +4 -2           src/dev.rs +1 -1           src/devserver.rs +3 -3
src/diagnostic.rs +24 -7        src/hir.rs +6 -3           src/lexer.rs +6 -6
src/lib.rs +2 -3                src/mobile.rs +3 -3        src/nir.rs +84 -54
src/parser.rs +78 -58           src/pkg.rs +7 -1           src/project.rs +16 -12
src/runtime.rs +11 -6           src/stdlib.rs +7 -1        src/vm.rs +10 -10
src/wasm_backend.rs +63 -37     tests/compiler_tests.rs +2 -2
tests/language_frontend_tests.rs +1 -4
tests/module_3_0_gate2_tests.rs +2 -2
tests/module_3_1_a4_tests.rs +1 -1
tests/module_3_1_a5_tests.rs +1 -1
tests/module_3_1_a6_tests.rs +1 -1
tests/module_3_1_a7_tests.rs +1 -1
tests/nir_validation_tests.rs +1 -1
TOTAL: +420 -260, 27 files
```

No CI workflow, lint configuration, `Cargo.toml`, Phase 2/Phase 3 report or example file was modified by C1.

---

## 3. Compatibility assessment

The following public API changes are intentional and are recorded here rather than silently introduced:

| Item | Before | After |
|---|---|---|
| `Diagnostic::error` | `Diagnostic` | `Box<Diagnostic>` |
| `Diagnostic::with_help` / `with_file` / `with_note` | `Self` | `Box<Self>` |
| `CliError::new` | `CliError` | `Box<CliError>` |
| `CliError::from_diagnostic_at` | `CliError` | `Box<CliError>` |
| `CliResult<T>` | `Result<T, CliError>` | `Result<T, Box<CliError>>` |
| `json_diagnostics` | `&[CliError]` | `&[Box<CliError>]` |
| `VmFailure::Unsupported` / `Runtime` payload | `Diagnostic` | `Box<Diagnostic>` |
| New alias | — | `DiagnosticResult<T>` |

Callers that construct diagnostics or errors directly must dereference the returned box where an unboxed value is
required. Existing field access, `Display`, `render`, JSON output and pattern matching on enum variants continue to work
through `Deref` or with the same variant names. No `#[allow]`, global lint suppression, CI weakening, feature change or
behavioural relaxation was introduced.

---

## 4. Verification

All commands were run from `C:\xampp\htdocs\nxl\compiler` after initializing the Visual Studio 2026 x64 environment,
with the explicitly selected `stable-x86_64-pc-windows-msvc` toolchain.

| Check | Command | Exit | Evidence log |
|---|---|---:|---|
| Compile all targets | `cargo +stable-x86_64-pc-windows-msvc check --all-targets` | 0 | `c1_check_final.log` |
| Clippy gate | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | 101 | `c1_clippy_final.log` |
| Formatting applied | `cargo +stable-x86_64-pc-windows-msvc fmt --all` | 0 | `c1_fmt_apply.log` |
| Formatting check | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | `c1_fmt_final.log` |
| Full workspace tests | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | 0 | `c1_full_workspace_final.log` |
| Targeted tests | `cargo +stable-x86_64-pc-windows-msvc test --test compiler_tests --test module_3_1_a6_tests --test module_3_1_a7_tests --test phase_2_handler_tests --test phase_3_task_api_tests -- --test-threads=1` | 0 | `c1_targeted_tests_final.log` |

Test counts after formatting:

```text
Full workspace: 52 result blocks, 1,319 passed, 0 failed, 0 ignored, 0 filtered out
Targeted:        5 result blocks,   406 passed, 0 failed, 0 ignored, 0 filtered out
```

The Clippy gate still exits non-zero because C2 is not authorised; all remaining findings are C2 lints. The exact
remaining breakdown is:

```text
3  too_many_arguments
2  manual_is_multiple_of
2  needless_borrow
1  collapsible_if
1  derivable_impls
1  format_in_format_args
1  manual_div_ceil
1  mem_replace_with_default
1  needless_bool
1  needless_lifetimes
1  unnecessary_sort_by
1  unnecessary_unwrap
```

No `result_large_err` finding remains. Formatting is applied to the C1 changes before final verification; the initial
format check found only long signatures introduced by this work package and no pre-existing formatting drift.

---

## 5. Remaining findings and stop gate

C1 has eliminated all 278 `result_large_err` findings. The remaining 16 lints are intentionally deferred to C2:
`too_many_arguments` (3), `needless_borrow` (2), `manual_is_multiple_of` (2), and one each of `collapsible_if`,
`derivable_impls`, `format_in_format_args`, `manual_div_ceil`, `mem_replace_with_default`, `needless_bool`,
`needless_lifetimes`, `unnecessary_sort_by` and `unnecessary_unwrap`.

The exact CI Clippy gate is therefore still red, and must remain so until C2 is authorised and completed. This report
does not declare CI green, release readiness or owner acceptance. C2 has not been started.

---

## 6. Git integrity

Post-change read-only checks:

```text
HEAD:              2203d916c4874e8bda020d1e089ee4cbc3a9493c
Branch:            main
Staged changes:    none (git diff --cached --stat empty)
Git mutations:     none
```

Working-tree modifications are limited to the previously accounted-for Phase 2/Phase 3 files plus the C1 source/test
changes and this report. No commit, stage, push, pull, merge, branch, tag, stash, reset, checkout replacement or history
rewrite was performed.

---

## 7. Evidence locations

- C0 baseline report: `CLIPPY_REMEDIATION_C0_BASELINE_REPORT.md`
- C0 raw Clippy log: `C:\Users\mirro\AppData\Local\Temp\opencode\c0_clippy.log`
- C0 inventory: `C:\Users\mirro\AppData\Local\Temp\opencode\c0_inventory.json`
- C1 pre-change backup: `C:\Users\mirro\AppData\Local\Temp\opencode\c1_pre_backup`
- C1 incremental compile checks: `c1_check1.log` … `c1_check6.log`
- C1 final compile check: `c1_check_final.log`
- C1 Clippy: `c1_clippy.log`, `c1_clippy_final.log`
- C1 formatting: `c1_fmt.log`, `c1_fmt_apply.log`, `c1_fmt_final.log`
- C1 tests: `c1_full_workspace.log`, `c1_targeted_tests.log`, `c1_full_workspace_final.log`, `c1_targeted_tests_final.log`

**Stop gate:** C1 complete; stop for owner review. C2 requires separate explicit written authorisation.
