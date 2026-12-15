# Repository-Wide Clippy Remediation — C0 Baseline Report

**Status:** C0 COMPLETE — STOP GATE ACTIVE  
**Programme:** Repository-Wide Clippy Remediation  
**Work package:** C0 — Baseline reproduction and inventory  
**Date:** 2026-11-30  
**Repository:** `C:\xampp\htdocs\nxl`  
**Detected HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c`  
**Expected baseline HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c`  
**Detected branch:** `main`  
**Source changes in C0:** none  
**Next action:** stop and await explicit owner authorisation for C1  

> C0 is evidence-only. No Rust source, test, CI configuration or workflow file was modified. Existing authorised but
> uncommitted Phase 2 and Phase 3 work was preserved.

---

## 1. Repository and working-tree baseline

### 1.1 Verified metadata

| Item | Result | Status |
|---|---|---|
| Repository path | `C:\xampp\htdocs\nxl` | Verified |
| HEAD | `2203d916c4874e8bda020d1e089ee4cbc3a9493c` | Verified |
| Expected baseline HEAD | `2203d916c4874e8bda020d1e089ee4cbc3a9493c` | Verified — matches |
| Branch | `main` | Verified |
| Staged changes | None; `git diff --cached --stat` empty | Verified |
| Unstaged tracked changes | 7 files, 217 insertions, 53 deletions | Verified |
| Untracked files | 21 files | Verified |
| Root-level `Cargo.toml` | Absent | Verified |
| Rust manifest used by CI | `compiler/Cargo.toml` | Verified |

HEAD matches the authorised baseline. The working tree contains previously accounted-for Phase 2 and Phase 3 changes;
no unaccounted source change was detected. No discrepancy requiring an early stop was found.

### 1.2 Tracked changes present before C0

```text
 M PRODUCTION_READINESS.md
 M compiler/src/handler.rs
 M compiler/src/lib.rs
 M compiler/src/vm.rs
 M compiler/src/web.rs
 M compiler/tests/phase_2_handler_tests.rs
 M examples/README.md
```

Unstaged diff stat:

```text
 PRODUCTION_READINESS.md                 | 178 ++++++++++++++++++++++++++++++--
 compiler/src/handler.rs                 |  12 +--
 compiler/src/lib.rs                     |   2 +-
 compiler/src/vm.rs                      |  34 +++----
 compiler/src/web.rs                     |  15 ++-
 compiler/tests/phase_2_handler_tests.rs |  16 ++-
 examples/README.md                      |  13 ++-
 7 files changed, 217 insertions(+), 53 deletions(-)
```

### 1.3 Untracked files present before C0

```text
PROGRAMME_B_PHASE_2_CLIPPY_BASELINE_COMPARISON_REPORT.md
PROGRAMME_B_PHASE_2_CLOSEOUT_REPORT.md
PROGRAMME_B_PHASE_2_FORMAL_ACCEPTANCE_CHECKLIST.md
PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md
PROGRAMME_B_PHASE_2_QUALITY_REMEDIATION_REPORT.md
PROGRAMME_B_PHASE_2_VERIFICATION_REPORT.md
PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md
PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md
PROGRAMME_B_PHASE_3_IMPLEMENTATION_REPORT.md
PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md
PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md
compiler/tests/phase_3_task_api_tests.rs
examples/task-management-api/README.md
examples/task-management-api/database/migrations/0001_create_tasks.sql
examples/task-management-api/handlers/create.nxl
examples/task-management-api/handlers/delete.nxl
examples/task-management-api/handlers/get_one.nxl
examples/task-management-api/handlers/list.nxl
examples/task-management-api/handlers/update.nxl
examples/task-management-api/nxl.toml
examples/task-management-api/src/main.nxl
```

These are the previously authorised Phase 2/Phase 3 reports, tests and Task Management API example files. SHA-256
hashes of all 21 untracked files were captured before source analysis at
`C:\Users\mirro\AppData\Local\Temp\opencode\c0_untracked_sha256.txt`.

The unstaged diff and staged diff were captured verbatim at:

- `C:\Users\mirro\AppData\Local\Temp\opencode\c0_unstaged.diff`
- `C:\Users\mirro\AppData\Local\Temp\opencode\c0_staged.diff`
- `C:\Users\mirro\AppData\Local\Temp\opencode\c0_status.txt`

## 2. CI gate identification

**Source inspected:** `.github/workflows/ci.yml`

| Field | Value |
|---|---|
| Workflow | `CI` |
| Clippy job | `clippy` (lines 19–27) |
| Runner | `ubuntu-latest` |
| Toolchain action | `dtolnay/rust-toolchain@stable` with `components: clippy` |
| Working directory | `compiler` |
| Exact CI command | `cargo clippy --all-targets -- -D warnings` |
| CI workflow modified in C0 | No |

Related local mirrors were identified in `scripts/ci.ps1:8-9`, `scripts/package-release.ps1:43-45` and
`scripts/package-release.sh:51-52`. None was modified.

The local reproduction uses the validated Windows host and the explicitly selected MSVC toolchain. It is the equivalent
of the CI Clippy command; the only differences are the host OS and the explicit toolchain suffix needed on this machine.

## 3. Environment and commands

### 3.1 Toolchain

All Cargo commands were run from `C:\xampp\htdocs\nxl\compiler` after initialising:

```text
C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat
```

Environment prefix:

```text
set "PATH=C:\Users\mirro\.cargo\bin;%PATH%"
```

Toolchain used for every Cargo command:

```text
rustc 1.100.0 (0ef1bc386 2026-11-09)
host: x86_64-pc-windows-msvc
release: 1.100.0
LLVM version: 23.1.5
cargo 1.100.0 (3acc79c0c 2026-11-05)
```

The machine default toolchain is reported as `stable-x86_64-pc-windows-gnu`, but it was **not** used for any C0 gate;
every command explicitly used `+stable-x86_64-pc-windows-msvc`.

### 3.2 Executed commands

| Purpose | Exact command | Exit | Result | Status |
|---|---|---:|---|---|
| Full Clippy gate | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | 101 | 294 findings | Verified |
| Machine-readable inventory | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets --message-format=short -- -D warnings` | 101 | Same 294 findings; used only for parsing | Verified |
| Formatting baseline | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | Clean | Verified |
| Full workspace tests | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | 0 | 52 result blocks, 1,319 passed, 0 failed | Verified |

Raw logs:

- `C:\Users\mirro\AppData\Local\Temp\opencode\c0_clippy.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\c0_clippy_short.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\c0_fmt_check.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\c0_full_workspace.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\c0_toolchain_msvc.log`

### 3.3 Regression baseline

Full workspace test computation from the 52 `test result:` blocks:

```text
result_lines=52
running_lines=52
passed=1319
failed=0
ignored=0
measured=0
filtered=0
running_sum=1319
```

Serial execution was used because of the documented `p6_rust_tests` concurrent-`rustc` stall on this host. No test was
ignored, measured separately or filtered out.

## 4. Baseline reconciliation

### 4.1 Exact category counts

| Lint | C0 count |
|---|---:|
| `result_large_err` | 278 |
| `too_many_arguments` | 3 |
| `needless_borrow` | 2 |
| `manual_is_multiple_of` | 2 |
| `collapsible_if` | 1 |
| `derivable_impls` | 1 |
| `format_in_format_args` | 1 |
| `manual_div_ceil` | 1 |
| `mem_replace_with_default` | 1 |
| `needless_bool` | 1 |
| `needless_lifetimes` | 1 |
| `unnecessary_sort_by` | 1 |
| `unnecessary_unwrap` | 1 |
| **Total** | **294** |

### 4.2 Comparison with the historical baseline

| Category | Historical baseline | C0 reproduced | Difference |
|---|---:|---:|---:|
| `result_large_err` | 278 | 278 | 0 |
| `too_many_arguments` | 3 | 3 | 0 |
| `needless_borrow` | 2 | 2 | 0 |
| `manual_is_multiple_of` | 2 | 2 | 0 |
| Other individual lint categories | 9 | 9 | 0 |
| **Total** | **294** | **294** | **0** |

The nine “other” categories are `collapsible_if`, `derivable_impls`, `format_in_format_args`, `manual_div_ceil`,
`mem_replace_with_default`, `needless_bool`, `needless_lifetimes`, `unnecessary_sort_by` and `unnecessary_unwrap`.
The exact C0 lint at `src\nir.rs:5136` is `needless_bool`.

No difference from the historical count was found; no forced reconciliation was applied.

### 4.3 Findings by file

| File | Count |
|---|---:|
| `src/nir.rs` | 59 |
| `src/parser.rs` | 56 |
| `src/cli.rs` | 54 |
| `src/wasm_backend.rs` | 36 |
| `src/mobile.rs` | 23 |
| `src/backend.rs` | 19 |
| `src/project.rs` | 11 |
| `src/vm.rs` | 10 |
| `src/lexer.rs` | 6 |
| `src/runtime.rs` | 6 |
| `src/hir.rs` | 4 |
| `src/devserver.rs` | 3 |
| `src/stdlib.rs` | 3 |
| `src/lib.rs` | 2 |
| `src/debugger.rs` | 1 |
| `src/dev.rs` | 1 |
| **Total** | **294** |

The six highest-count files match the historical baseline exactly: `nir.rs` 59, `parser.rs` 56, `cli.rs` 54,
`wasm_backend.rs` 36, `mobile.rs` 23 and `backend.rs` 19.

## 5. `result_large_err` root-cause analysis

All 278 `result_large_err` findings are caused by three error types. No finding is caused by an unrelated or isolated
implementation choice.

| Error type | Findings | Reported `Err` size | Primary source |
|---|---:|---:|---|
| `diagnostic::Diagnostic` | 202 | at least 144 bytes | `compiler/src/diagnostic.rs:66-81` |
| `cli::CliError` | 75 | at least 224 bytes | `compiler/src/cli.rs:19-46` |
| `vm::VmFailure` | 1 | variants at least 144 bytes | `compiler/src/vm.rs:3758-3766` |

### 5.1 `Diagnostic`

Verified definition at `compiler/src/diagnostic.rs:66-81`:

```rust
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    pub help: Option<String>,
    pub file: Option<String>,
    pub notes: Vec<DiagnosticNote>,
}
```

Supporting types:

- `Severity` — `diagnostic.rs:3-9`.
- `DiagnosticNote` — `diagnostic.rs:28-35`, containing `message: String`, `file: Option<String>` and `span: Option<Span>`.
- `Span` — `compiler/src/source.rs:1-5`, containing two `usize` values.

`Diagnostic` is publicly exposed through `compiler/src/lib.rs:9` (`pub mod diagnostic`). Its constructors and rendering
methods are public: `error` at `diagnostic.rs:84`, `with_help` at `:96`, `with_file` at `:102`, `with_note` at `:108`
and `render` at `:117-159`.

Most of the 202 findings are compiler helper and backend functions returning `Result<_, Diagnostic>` directly. These
are shared across parser, HIR, NIR, backend, runtime, WASM, project, CLI, lexer, debugger, dev server and VM modules.

### 5.2 `CliError`

Verified definition at `compiler/src/cli.rs:19-46`:

```rust
pub struct CliError {
    pub code: String,
    pub message: String,
    pub severity: String,
    pub file: Option<String>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub help: Option<String>,
    pub notes: Vec<DiagnosticNote>,
    pub rendered: Option<String>,
    pub additional: Vec<CliError>,
}
```

`CliResult<T>` is currently unboxed at `cli.rs:165`:

```rust
pub type CliResult<T> = Result<T, CliError>;
```

`CliError` is publicly exposed through `compiler/src/lib.rs:4` (`pub mod cli`). Important behaviour to preserve:

- `new` — `cli.rs:48-62`.
- `from_diagnostic_at` — `cli.rs:70-85`.
- `to_json` — `cli.rs:93-116`.
- `Display` — `cli.rs:121-127`.
- `From<Diagnostic>` — `cli.rs:131-146`.
- `From<PkgError>` — `cli.rs:148-163`.
- `json_diagnostics` — `cli.rs:198-207`.
- `human_error` — `cli.rs:215-222`.

### 5.3 `VmFailure`

Verified definition at `compiler/src/vm.rs:3758-3766`:

```rust
pub enum VmFailure {
    Unsupported(Diagnostic),
    Runtime(Diagnostic),
}
```

The single finding is `compiler/src/vm.rs:3770`:

```rust
pub fn try_execute(module: &Module) -> Result<VmResult, VmFailure>
```

`VmFailure` is destructured at `vm.rs:3777-3779` and `cli.rs:1879-1884`. Boxing its `Diagnostic` payloads would require
those match arms to pass a dereferenced diagnostic into existing helpers.

### 5.4 Existing aliases and boxed precedent

| Alias | Location | Current definition | Implicated |
|---|---|---|---|
| `CliResult<T>` | `cli.rs:165` | `Result<T, CliError>` | Yes |
| `StdResult<T>` | `stdlib.rs:60` | `Result<T, StdlibError>` | No |
| `PkgResult<T>` | `pkg.rs:59` | `Result<T, PkgError>` | No |
| `NdbResult<T>` | `ndb.rs:85` | `Result<T, NdbError>` | No |

The only existing boxed Rust error return in `compiler/src` is `vm::execute_handler` at `vm.rs:3823`, which returns
`Result<VmResult, Box<Diagnostic>>`. Its consumer at `handler.rs:238-240` accesses `diagnostic.message` directly, showing
that field access through `Box` auto-derefs without changing rendering behaviour.

There is no `Box<dyn std::error::Error>` pattern in the compiler Rust sources. There is no Serde derive on `Diagnostic`
or `CliError`; JSON is built manually, so boxing the `Err` payload does not itself change the wire format.

### 5.5 Compatibility risks identified

| Risk | Scope | Assessment |
|---|---|---|
| Public signature change | Internal and public | Changing `CliResult<T>` or introducing a boxed `DiagnosticResult<T>` is semver-visible wherever explicit `Result<_, Diagnostic>`/`CliError` types appear. |
| Construction sites | Internal | `Err(Diagnostic::error(...))` and `CliError` helpers would need boxing or a narrow helper. |
| Cross-boundary `?` | Internal | `Result<T, Diagnostic>` to `Result<T, Box<Diagnostic>>` needs explicit `Box::new`/`map_err(Box::new)` at boundaries. |
| `VmFailure` pattern matches | Internal | Boxed payloads bind `Box<Diagnostic>`; helpers may need `&*diagnostic`. |
| Diagnostic slices | Internal/public | `json_diagnostics(&[e])`/`human_error(&[e])` call sites expect `&[CliError]` and would need a boxed-compatible wrapper or generic borrow. |
| Tests with explicit error types | Tests | Helpers returning `Diagnostic` or comparing explicit `Diagnostic` values need type updates or dereferencing. |
| Hot-path allocation | Runtime | Error paths are cold; one allocation per failure is acceptable, but this must be recorded rather than assumed. |

## 6. Existing lint suppressions

No global or blanket suppression was found. Specifically, there is no `allow(clippy::result_large_err)` anywhere in the
repository.

| Location | Attribute | C0 assessment |
|---|---|---|
| `src/backend.rs:1682` | `#[allow(clippy::only_used_in_recursion)]` | Narrow; comment at `:1680-1681` explains recursive forwarding. |
| `src/ndb.rs:1814` | `#[allow(unused)]` | Narrow and unrelated to Clippy quality gate. |
| `src/nir.rs:8063` | `#[allow(clippy::too_many_arguments)]` | Narrow; eight distinct lowering inputs. |
| `src/vm.rs:1029` | `#[allow(clippy::too_many_arguments)]` | Narrow; bytecode emitter state plumbing. |
| `src/vm.rs:1565` | `#[allow(clippy::too_many_arguments)]` | Narrow; may be unnecessary but harmless. |
| `src/vm.rs:1681` | `#[allow(clippy::too_many_arguments)]` | Narrow; may be unnecessary but harmless. |
| `src/wasm_backend.rs:1005` | `#[allow(clippy::too_many_arguments)]` | Narrow; seven-argument analyser. |
| `src/wasm_backend.rs:1240` | `#[allow(dead_code)]` | Narrow and unrelated. |
| `src/wasm_backend.rs:2283` | `#[allow(clippy::too_many_arguments)]` | Narrow; low-level binary assembler. |

No existing suppression was modified or added during C0.

## 7. Non-`result_large_err` findings

The 16 remaining findings are small, local lints. They are listed here for C2 planning; none was changed in C0.

| ID | File | Line:Col | Lint | Message | Suggested correction |
|---|---|---:|---|---|---|
| C0-081 | `src/hir.rs` | 313:9 | `collapsible_if` | this `if` statement can be collapsed | collapse nested if block |
| C0-082 | `src/hir.rs` | 667:1 | `too_many_arguments` | this function has too many arguments (8/7) | No specific machine suggestion; inspect diagnostic block. |
| C0-108 | `src/mobile.rs` | 1038:18 | `needless_lifetimes` | the following explicit lifetimes could be elided: 'a | elide the lifetimes |
| C0-130 | `src/nir.rs` | 4558:21 | `mem_replace_with_default` | replacing a value of type `T` with `T::default()` | consider using |
| C0-131 | `src/nir.rs` | 5136:9 | `needless_bool` | this `if` guard returns a bool literal and is followed by another | you can reduce it to: `Self::statement_returns_on_all_paths(last) |
| C0-156 | `src/nir.rs` | 7557:67 | `needless_borrow` | this expression creates a reference which is immediately dereferenced by the compiler | change this to: `field |
| C0-157 | `src/nir.rs` | 7558:54 | `needless_borrow` | this expression creates a reference which is immediately dereferenced by the compiler | change this to: `field |
| C0-165 | `src/nir.rs` | 8576:5 | `too_many_arguments` | this function has too many arguments (8/7) | No specific machine suggestion; inspect diagnostic block. |
| C0-230 | `src/project.rs` | 130:1 | `too_many_arguments` | this function has too many arguments (8/7) | No specific machine suggestion; inspect diagnostic block. |
| C0-232 | `src/project.rs` | 382:28 | `format_in_format_args` | `format!` in `format!` args | combine the `format!(..)` arguments with the outer `format!(..)` call; or consider changing `format!` to `format_args! |
| C0-244 | `src/stdlib.rs` | 1383:12 | `manual_is_multiple_of` | manual implementation of `.is_multiple_of()` | replace with: `!s.len().is_multiple_of(2) |
| C0-245 | `src/stdlib.rs` | 1426:45 | `manual_div_ceil` | manually reimplementing `div_ceil` | consider using `.div_ceil()`: |
| C0-246 | `src/stdlib.rs` | 1451:12 | `manual_is_multiple_of` | manual implementation of `.is_multiple_of()` | replace with: `!s.len().is_multiple_of(4) |
| C0-252 | `src/vm.rs` | 3446:38 | `unnecessary_unwrap` | called `unwrap` on `self.step` after checking its variant with `is_some` | try: `if let Some(<item>) = &self.step |
| C0-259 | `src/wasm_backend.rs` | 210:1 | `derivable_impls` | this `impl` can be derived | replace the manual implementation with a derive attribute |
| C0-271 | `src/wasm_backend.rs` | 1451:5 | `unnecessary_sort_by` | consider using `sort_by_key` | try |

## 8. Proposed remediation order

The following order is proposed for owner decision; it is not executed by C0.

1. **C1 — large error types.** Introduce boxed error aliases or boxed payloads at the smallest safe boundaries;
   preserve `Diagnostic`, `CliError`, rendering and JSON output; migrate leaf modules first; then public boundaries.
   Re-run Clippy and targeted tests; stop for owner review.
2. **C2 — remaining 16 lints.** Resolve each lint with the smallest behaviour-preserving source change. Do not add new
   blanket suppressions. Re-run Clippy; stop for owner review.
3. **C3 — regression verification.** Re-run formatting, full workspace tests, Phase 2 handler tests and Phase 3 Task
   Management API tests. Stop for owner review.
4. **C4 — CI gate restoration.** Re-run the exact gate locally, confirm workflow unchanged and no lint bypass.
5. **C5 — formal closure.** Produce the final closure package with owner acceptance left blank.

The key architectural decision for C1 is to box the `Err` payload, not to erase diagnostic detail or replace typed
errors with generic strings. Because the relevant errors are on failure paths, the added allocation should not affect
success-path execution; this must nevertheless be verified in C1/C3.

## 9. Full lint inventory

The following 294 rows are the complete C0 finding inventory, parsed from the full Clippy diagnostic log. IDs are
stable C0 tracking identifiers. “Suggested correction” is the machine diagnostic text where available.
“Potential impact” is a category-level compatibility assessment.

| ID | File | Line:Col | Lint | Message | Suggested correction | Error type | Potential impact |
|---|---|---:|---|---|---|---|---|
| C0-001 | `src/backend.rs` | 24:43 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-002 | `src/backend.rs` | 30:46 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-003 | `src/backend.rs` | 46:47 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-004 | `src/backend.rs` | 191:26 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-005 | `src/backend.rs` | 393:57 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-006 | `src/backend.rs` | 533:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-007 | `src/backend.rs` | 551:70 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-008 | `src/backend.rs` | 573:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-009 | `src/backend.rs` | 631:71 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-010 | `src/backend.rs` | 643:66 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-011 | `src/backend.rs` | 1162:61 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-012 | `src/backend.rs` | 1238:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-013 | `src/backend.rs` | 1309:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-014 | `src/backend.rs` | 1420:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-015 | `src/backend.rs` | 1550:26 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-016 | `src/backend.rs` | 1577:57 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-017 | `src/backend.rs` | 1669:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-018 | `src/backend.rs` | 1687:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-019 | `src/backend.rs` | 1978:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-020 | `src/cli.rs` | 411:39 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-021 | `src/cli.rs` | 563:57 | `result_large_err` | the `Err`-variant returned from this closure is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-022 | `src/cli.rs` | 922:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-023 | `src/cli.rs` | 1005:32 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-024 | `src/cli.rs` | 1508:61 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-025 | `src/cli.rs` | 1517:77 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-026 | `src/cli.rs` | 1659:31 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-027 | `src/cli.rs` | 1663:22 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-028 | `src/cli.rs` | 1689:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-029 | `src/cli.rs` | 1709:70 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-030 | `src/cli.rs` | 1725:53 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-031 | `src/cli.rs` | 1749:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-032 | `src/cli.rs` | 1766:51 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-033 | `src/cli.rs` | 1788:52 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-034 | `src/cli.rs` | 1793:48 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-035 | `src/cli.rs` | 1843:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-036 | `src/cli.rs` | 1852:51 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-037 | `src/cli.rs` | 1876:46 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-038 | `src/cli.rs` | 1901:54 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-039 | `src/cli.rs` | 1964:22 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-040 | `src/cli.rs` | 2065:21 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-041 | `src/cli.rs` | 2175:40 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-042 | `src/cli.rs` | 2230:39 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-043 | `src/cli.rs` | 2263:68 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-044 | `src/cli.rs` | 2290:54 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-045 | `src/cli.rs` | 2299:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-046 | `src/cli.rs` | 2332:60 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-047 | `src/cli.rs` | 2521:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-048 | `src/cli.rs` | 2565:58 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-049 | `src/cli.rs` | 2569:48 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-050 | `src/cli.rs` | 2574:80 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-051 | `src/cli.rs` | 2621:50 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-052 | `src/cli.rs` | 2660:38 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-053 | `src/cli.rs` | 2671:37 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-054 | `src/cli.rs` | 2680:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-055 | `src/cli.rs` | 2696:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-056 | `src/cli.rs` | 2730:63 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-057 | `src/cli.rs` | 2751:56 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-058 | `src/cli.rs` | 2800:64 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-059 | `src/cli.rs` | 2809:37 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-060 | `src/cli.rs` | 2819:62 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-061 | `src/cli.rs` | 2855:52 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-062 | `src/cli.rs` | 2860:38 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-063 | `src/cli.rs` | 2868:39 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-064 | `src/cli.rs` | 2876:55 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-065 | `src/cli.rs` | 2893:65 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-066 | `src/cli.rs` | 2912:35 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-067 | `src/cli.rs` | 2922:37 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-068 | `src/cli.rs` | 2937:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-069 | `src/cli.rs` | 2963:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-070 | `src/cli.rs` | 2972:50 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-071 | `src/cli.rs` | 2982:54 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-072 | `src/cli.rs` | 2986:51 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-073 | `src/cli.rs` | 2990:52 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-074 | `src/debugger.rs` | 190:61 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-075 | `src/dev.rs` | 56:29 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-076 | `src/devserver.rs` | 247:43 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-077 | `src/devserver.rs` | 292:50 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-078 | `src/devserver.rs` | 303:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-079 | `src/hir.rs` | 38:70 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-080 | `src/hir.rs` | 46:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-081 | `src/hir.rs` | 313:9 | `collapsible_if` | this `if` statement can be collapsed | collapse nested if block | n/a | Low risk; preserve boolean short-circuit behaviour. |
| C0-082 | `src/hir.rs` | 667:1 | `too_many_arguments` | this function has too many arguments (8/7) | No specific machine suggestion; inspect diagnostic block. | n/a | Parameter grouping may affect internal/public signatures; preserve call semantics. |
| C0-083 | `src/lexer.rs` | 122:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-084 | `src/lexer.rs` | 141:25 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-085 | `src/lexer.rs` | 254:41 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-086 | `src/lexer.rs` | 336:29 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-087 | `src/lexer.rs` | 408:29 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-088 | `src/lexer.rs` | 492:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-089 | `src/mobile.rs` | 79:32 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-090 | `src/mobile.rs` | 99:53 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-091 | `src/mobile.rs` | 242:35 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-092 | `src/mobile.rs` | 393:44 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-093 | `src/mobile.rs` | 413:54 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-094 | `src/mobile.rs` | 429:47 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-095 | `src/mobile.rs` | 446:59 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-096 | `src/mobile.rs` | 485:59 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-097 | `src/mobile.rs` | 589:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-098 | `src/mobile.rs` | 666:63 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-099 | `src/mobile.rs` | 713:48 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-100 | `src/mobile.rs` | 728:52 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-101 | `src/mobile.rs` | 751:35 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-102 | `src/mobile.rs` | 815:72 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-103 | `src/mobile.rs` | 850:48 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-104 | `src/mobile.rs` | 878:32 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-105 | `src/mobile.rs` | 915:34 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-106 | `src/mobile.rs` | 947:30 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-107 | `src/mobile.rs` | 964:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-108 | `src/mobile.rs` | 1038:18 | `needless_lifetimes` | the following explicit lifetimes could be elided: 'a | elide the lifetimes | n/a | Low risk; elision must preserve inferred lifetimes. |
| C0-109 | `src/mobile.rs` | 1066:44 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-110 | `src/mobile.rs` | 1102:43 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-111 | `src/mobile.rs` | 1115:14 | `result_large_err` | the `Err`-variant returned from this closure is very large | try reducing the size of `cli::CliError`, for example by boxing large elements or replacing it with | CliError (224 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-112 | `src/nir.rs` | 739:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-113 | `src/nir.rs` | 744:50 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-114 | `src/nir.rs` | 764:54 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-115 | `src/nir.rs` | 1093:60 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-116 | `src/nir.rs` | 1097:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-117 | `src/nir.rs` | 1139:55 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-118 | `src/nir.rs` | 1143:42 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-119 | `src/nir.rs` | 1174:62 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-120 | `src/nir.rs` | 1183:59 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-121 | `src/nir.rs` | 1229:68 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-122 | `src/nir.rs` | 1590:29 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-123 | `src/nir.rs` | 1749:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-124 | `src/nir.rs` | 2118:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-125 | `src/nir.rs` | 2256:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-126 | `src/nir.rs` | 3877:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-127 | `src/nir.rs` | 3902:22 | `result_large_err` | the `Err`-variant returned from this closure is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-128 | `src/nir.rs` | 3954:61 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-129 | `src/nir.rs` | 4321:26 | `result_large_err` | the `Err`-variant returned from this closure is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-130 | `src/nir.rs` | 4558:21 | `mem_replace_with_default` | replacing a value of type `T` with `T::default()` | consider using | n/a | Low risk; preserve replacement/default semantics. |
| C0-131 | `src/nir.rs` | 5136:9 | `needless_bool` | this `if` guard returns a bool literal and is followed by another | you can reduce it to: `Self::statement_returns_on_all_paths(last) | n/a | Low risk; preserve truth table exactly. |
| C0-132 | `src/nir.rs` | 5214:72 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-133 | `src/nir.rs` | 5405:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-134 | `src/nir.rs` | 5542:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-135 | `src/nir.rs` | 5623:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-136 | `src/nir.rs` | 5773:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-137 | `src/nir.rs` | 5787:18 | `result_large_err` | the `Err`-variant returned from this closure is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-138 | `src/nir.rs` | 5953:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-139 | `src/nir.rs` | 6275:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-140 | `src/nir.rs` | 6414:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-141 | `src/nir.rs` | 6458:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-142 | `src/nir.rs` | 6490:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-143 | `src/nir.rs` | 6538:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-144 | `src/nir.rs` | 6583:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-145 | `src/nir.rs` | 6626:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-146 | `src/nir.rs` | 6647:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-147 | `src/nir.rs` | 6697:59 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-148 | `src/nir.rs` | 6764:61 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-149 | `src/nir.rs` | 6787:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-150 | `src/nir.rs` | 6807:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-151 | `src/nir.rs` | 6866:67 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-152 | `src/nir.rs` | 7044:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-153 | `src/nir.rs` | 7280:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-154 | `src/nir.rs` | 7384:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-155 | `src/nir.rs` | 7452:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-156 | `src/nir.rs` | 7557:67 | `needless_borrow` | this expression creates a reference which is immediately dereferenced by the compiler | change this to: `field | n/a | Low risk; preserve lifetimes and ownership, avoid replacement clones. |
| C0-157 | `src/nir.rs` | 7558:54 | `needless_borrow` | this expression creates a reference which is immediately dereferenced by the compiler | change this to: `field | n/a | Low risk; preserve lifetimes and ownership, avoid replacement clones. |
| C0-158 | `src/nir.rs` | 7695:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-159 | `src/nir.rs` | 7776:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-160 | `src/nir.rs` | 7893:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-161 | `src/nir.rs` | 8073:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-162 | `src/nir.rs` | 8353:66 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-163 | `src/nir.rs` | 8467:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-164 | `src/nir.rs` | 8585:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-165 | `src/nir.rs` | 8576:5 | `too_many_arguments` | this function has too many arguments (8/7) | No specific machine suggestion; inspect diagnostic block. | n/a | Parameter grouping may affect internal/public signatures; preserve call semantics. |
| C0-166 | `src/nir.rs` | 8623:30 | `result_large_err` | the `Err`-variant returned from this closure is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-167 | `src/nir.rs` | 8755:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-168 | `src/nir.rs` | 8905:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-169 | `src/nir.rs` | 8947:58 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-170 | `src/nir.rs` | 11079:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-171 | `src/parser.rs` | 21:31 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-172 | `src/parser.rs` | 29:47 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-173 | `src/parser.rs` | 38:32 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-174 | `src/parser.rs` | 198:43 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-175 | `src/parser.rs` | 251:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-176 | `src/parser.rs` | 311:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-177 | `src/parser.rs` | 339:35 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-178 | `src/parser.rs` | 368:38 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-179 | `src/parser.rs` | 395:62 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-180 | `src/parser.rs` | 515:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-181 | `src/parser.rs` | 550:41 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-182 | `src/parser.rs` | 567:39 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-183 | `src/parser.rs` | 587:27 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-184 | `src/parser.rs` | 613:57 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-185 | `src/parser.rs` | 624:35 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-186 | `src/parser.rs` | 664:38 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-187 | `src/parser.rs` | 720:35 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-188 | `src/parser.rs` | 744:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-189 | `src/parser.rs` | 758:38 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-190 | `src/parser.rs` | 769:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-191 | `src/parser.rs` | 810:38 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-192 | `src/parser.rs` | 822:34 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-193 | `src/parser.rs` | 861:30 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-194 | `src/parser.rs` | 881:38 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-195 | `src/parser.rs` | 937:56 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-196 | `src/parser.rs` | 951:28 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-197 | `src/parser.rs` | 956:52 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-198 | `src/parser.rs` | 968:38 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-199 | `src/parser.rs` | 1018:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-200 | `src/parser.rs` | 1022:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-201 | `src/parser.rs` | 1051:34 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-202 | `src/parser.rs` | 1070:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-203 | `src/parser.rs` | 1080:34 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-204 | `src/parser.rs` | 1090:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-205 | `src/parser.rs` | 1097:34 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-206 | `src/parser.rs` | 1104:34 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-207 | `src/parser.rs` | 1111:31 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-208 | `src/parser.rs` | 1121:33 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-209 | `src/parser.rs` | 1136:28 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-210 | `src/parser.rs` | 1146:27 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-211 | `src/parser.rs` | 1156:29 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-212 | `src/parser.rs` | 1171:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-213 | `src/parser.rs` | 1192:28 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-214 | `src/parser.rs` | 1234:30 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-215 | `src/parser.rs` | 1337:30 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-216 | `src/parser.rs` | 1421:49 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-217 | `src/parser.rs` | 1450:49 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-218 | `src/parser.rs` | 1467:54 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-219 | `src/parser.rs` | 1514:69 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-220 | `src/parser.rs` | 1536:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-221 | `src/parser.rs` | 1549:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-222 | `src/parser.rs` | 1568:50 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-223 | `src/parser.rs` | 1597:55 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-224 | `src/parser.rs` | 1616:63 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-225 | `src/parser.rs` | 1625:58 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-226 | `src/parser.rs` | 1702:29 | `result_large_err` | the `Err`-variant returned from this closure is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-227 | `src/project.rs` | 96:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-228 | `src/project.rs` | 112:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-229 | `src/project.rs` | 139:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-230 | `src/project.rs` | 130:1 | `too_many_arguments` | this function has too many arguments (8/7) | No specific machine suggestion; inspect diagnostic block. | n/a | Parameter grouping may affect internal/public signatures; preserve call semantics. |
| C0-231 | `src/project.rs` | 361:59 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-232 | `src/project.rs` | 382:28 | `format_in_format_args` | `format!` in `format!` args | combine the `format!(..)` arguments with the outer `format!(..)` call; or consider changing `format!` to `format_args! | n/a | Low risk; preserve formatted output exactly. |
| C0-233 | `src/project.rs` | 398:56 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-234 | `src/project.rs` | 524:58 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-235 | `src/project.rs` | 703:46 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-236 | `src/project.rs` | 720:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-237 | `src/project.rs` | 737:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-238 | `src/runtime.rs` | 99:47 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-239 | `src/runtime.rs` | 105:62 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-240 | `src/runtime.rs` | 115:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-241 | `src/runtime.rs` | 124:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-242 | `src/runtime.rs` | 249:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-243 | `src/runtime.rs` | 254:51 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-244 | `src/stdlib.rs` | 1383:12 | `manual_is_multiple_of` | manual implementation of `.is_multiple_of()` | replace with: `!s.len().is_multiple_of(2) | n/a | Low risk; preserve arithmetic and division-by-zero semantics. |
| C0-245 | `src/stdlib.rs` | 1426:45 | `manual_div_ceil` | manually reimplementing `div_ceil` | consider using `.div_ceil()`: | n/a | Low risk; preserve integer overflow and division semantics. |
| C0-246 | `src/stdlib.rs` | 1451:12 | `manual_is_multiple_of` | manual implementation of `.is_multiple_of()` | replace with: `!s.len().is_multiple_of(4) | n/a | Low risk; preserve arithmetic and division-by-zero semantics. |
| C0-247 | `src/vm.rs` | 875:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-248 | `src/vm.rs` | 895:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-249 | `src/vm.rs` | 1039:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-250 | `src/vm.rs` | 1573:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-251 | `src/vm.rs` | 1689:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-252 | `src/vm.rs` | 3446:38 | `unnecessary_unwrap` | called `unwrap` on `self.step` after checking its variant with `is_some` | try: `if let Some(<item>) = &self.step | n/a | Control-flow change; preserve failure path and resulting value. |
| C0-253 | `src/vm.rs` | 3770:40 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `vm::VmFailure`, for example by boxing large elements or replacing it with | VmFailure (Diagnostic variants, 144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-254 | `src/vm.rs` | 3776:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-255 | `src/vm.rs` | 3783:54 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-256 | `src/vm.rs` | 4001:36 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-257 | `src/wasm_backend.rs` | 51:45 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-258 | `src/wasm_backend.rs` | 57:48 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-259 | `src/wasm_backend.rs` | 210:1 | `derivable_impls` | this `impl` can be derived | replace the manual implementation with a derive attribute | n/a | Low risk; derived trait behaviour must match hand-written implementation. |
| C0-260 | `src/wasm_backend.rs` | 220:44 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-261 | `src/wasm_backend.rs` | 233:42 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-262 | `src/wasm_backend.rs` | 419:62 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-263 | `src/wasm_backend.rs` | 470:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-264 | `src/wasm_backend.rs` | 490:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-265 | `src/wasm_backend.rs` | 537:69 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-266 | `src/wasm_backend.rs` | 563:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-267 | `src/wasm_backend.rs` | 588:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-268 | `src/wasm_backend.rs` | 1014:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-269 | `src/wasm_backend.rs` | 1138:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-270 | `src/wasm_backend.rs` | 1379:6 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-271 | `src/wasm_backend.rs` | 1451:5 | `unnecessary_sort_by` | consider using `sort_by_key` | try | n/a | Low risk; preserve sort key and stability assumptions. |
| C0-272 | `src/wasm_backend.rs` | 1492:52 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-273 | `src/wasm_backend.rs` | 1502:60 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-274 | `src/wasm_backend.rs` | 1509:60 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-275 | `src/wasm_backend.rs` | 1516:53 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-276 | `src/wasm_backend.rs` | 1526:54 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-277 | `src/wasm_backend.rs` | 1543:66 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-278 | `src/wasm_backend.rs` | 1559:62 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-279 | `src/wasm_backend.rs` | 1569:56 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-280 | `src/wasm_backend.rs` | 1584:56 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-281 | `src/wasm_backend.rs` | 1591:59 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-282 | `src/wasm_backend.rs` | 1598:45 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-283 | `src/wasm_backend.rs` | 1611:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-284 | `src/wasm_backend.rs` | 1641:70 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-285 | `src/wasm_backend.rs` | 1654:59 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-286 | `src/wasm_backend.rs` | 1735:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-287 | `src/wasm_backend.rs` | 1777:49 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-288 | `src/wasm_backend.rs` | 1791:54 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-289 | `src/wasm_backend.rs` | 1841:69 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-290 | `src/wasm_backend.rs` | 2090:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-291 | `src/wasm_backend.rs` | 2141:10 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-292 | `src/wasm_backend.rs` | 2243:61 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-293 | `src/lib.rs` | 41:45 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |
| C0-294 | `src/lib.rs` | 46:47 | `result_large_err` | the `Err`-variant returned from this function is very large | try reducing the size of `diagnostic::Diagnostic`, for example by boxing large elements or replacing it | Diagnostic (144 bytes) | API/error-shape change if boxed; preserve diagnostics and rendering; cold-path allocation. |

## 10. Evidence standard and C0 status

| Item | Status | Evidence |
|---|---|---|
| Repository path, HEAD, branch | Verified | Git commands in §1 |
| Existing staged/unstaged/untracked changes | Verified | Git status/diff/hash logs in §1 |
| CI command and working directory | Verified | `.github/workflows/ci.yml` lines 19–27 |
| Clippy failure reproduced | Verified | `c0_clippy.log`, exit 101 |
| Complete finding inventory | Verified | §9, 294 rows |
| Historical baseline reconciliation | Verified | §4.2, exact match |
| Formatting baseline | Verified | `c0_fmt_check.log`, exit 0 |
| Full workspace test baseline | Verified | `c0_full_workspace.log`, exit 0 |
| Large error root causes | Verified | §5 source inspection |
| Existing suppressions | Verified | §6 |
| Source remediation | Not applicable | Explicitly out of scope for C0 |
| Phase 4 / production-readiness changes | Not applicable | Explicitly out of scope |

No source file was modified during C0. No Git mutation was performed.

## 11. C0 STOP GATE

C0 is complete. This report records baseline evidence only. No C1 source remediation, C2 lint change, C3 regression run,
C4 CI change or C5 closure decision has been performed.

Work must stop here until an explicit owner instruction authorises continuation to **C1 — Large Error Type Remediation**.
Programme B Phase 4 remains separate, unstarted and unauthorised. This report does not declare production readiness or
Release 1.0 readiness.
