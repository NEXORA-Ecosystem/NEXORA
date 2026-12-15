# Programme B — Phase 2 Quality Remediation Report

**Task:** Phase 2 quality remediation and verification closure
**Date:** 2026-11-27–28
**Repository:** `C:\xampp\htdocs\nxl`
**Baseline HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c`
**Acceptance status:** ACCEPTED WITH DOCUMENTED EXCEPTIONS by subsequent owner decision recorded in `PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md`. No release tag or production-readiness claim resulted.

---

## 1. Authorised scope

The owner explicitly authorised:

1. PR-5 formatting-only remediation.
2. Minimal correction of the Phase 2-specific Clippy findings.
3. Investigation and classification of the remaining Clippy backlog.
4. Full regression and CI-gate verification.
5. Updated remediation and verification reports.

Exclusions observed: no new framework features, no Phase 3 implementation, no unrelated refactoring, no Git mutations, no release declaration, and no formal Phase 2 acceptance.

## 2. Changes made

### 2.1 PR-5 formatting-only remediation

Command:

```text
cargo +stable-x86_64-pc-windows-msvc fmt --all
```

Exit: **0**.

Rustfmt changed exactly the five files previously listed in PR-5:

- `compiler/src/handler.rs`
- `compiler/src/lib.rs`
- `compiler/src/vm.rs`
- `compiler/src/web.rs`
- `compiler/tests/phase_2_handler_tests.rs`

The changes are formatting-only: line wrapping, removal of trailing commas in multi-line signatures/types, and rustfmt's alphabetical ordering of `pub mod` declarations in `lib.rs`. No test logic or handler behaviour was changed.

### 2.2 Minimal Phase 2 Clippy correction

The fresh Clippy log contained **two**, not one, Phase 2-specific `result_large_err` findings with the same root cause:

- `src/handler.rs:232:47` — the `spawn_blocking` closure returned `Result<VmResult, Diagnostic>`.
- `src\vm.rs:3823:6` — `execute_handler` returned `Result<VmResult, Diagnostic>`.

Clippy's own guidance was to box the large error. The minimal correction changed only `execute_handler`'s return type to `Result<VmResult, Box<Diagnostic>>`:

```rust
pub fn execute_handler(
    program: &Arc<CompiledProgram>,
    name: &str,
    args: Vec<Value>,
) -> Result<VmResult, Box<Diagnostic>> {
```

`Box<Diagnostic>` is produced through the standard `?` conversion from `Diagnostic`; no error information is lost. There is exactly one caller (`handler.rs::respond`), which pattern-matches `Ok(Err(diagnostic))` and reads `diagnostic.message` through auto-deref. No caller-side logic change was needed, and the public function's error payload is now boxed on the cold error path.

This is the only non-formatting source change in the task.

## 3. Verification after remediation

All cargo commands ran from `C:\xampp\htdocs\nxl\compiler` under `vcvars64.bat` with `C:\Users\mirro\.cargo\bin` on `PATH`, using `stable-x86_64-pc-windows-msvc` (cargo/rustc 1.100.0).

| Gate | Command | Exit | Result |
|---|---|---|---|
| Formatting | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | **0** | PASS — no rustfmt diffs |
| Phase 2 tests | `cargo +stable-x86_64-pc-windows-msvc test --test phase_2_handler_tests` | **0** | PASS — 19 passed, 0 failed, 0 ignored, 0 measured, 0 filtered |
| Full workspace | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | **0** | PASS — 51 result lines: **1,314 passed, 0 failed, 0 ignored, 0 filtered**; doc-tests 0 |
| CI Clippy gate | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | **101** | FAIL — 294 pre-existing lint errors; no Phase 2 finding remains |

Three environment interruptions occurred during full-suite re-verification:

1. The first attempt was killed by a server restart after compilation began; its partial log was discarded.
2. A later attempt failed to link with `LNK1285: corrupt PDB file ... delete and rebuild`. The single stale `.pdb` build artifact was removed; no source or test file was involved.
3. Another attempt stalled in `p6_rust_tests`, where two tests concurrently spawn `rustc`. That target passed **6/6 in 73.24 s** with `cargo +stable-x86_64-pc-windows-msvc test --test p6_rust_tests -- --test-threads=1 --nocapture`.

The final full-suite gate was therefore run with test threads serialized. No test was skipped, and none of these interruptions is a source-code regression.

## 4. Remaining Clippy backlog classification

The CI Clippy gate is still red. The backlog dropped from **296** to **294** errors: the two Phase 2 findings are gone. No remaining diagnostic points into `src/handler.rs`, and none points at `src\vm.rs:3823`.

### 4.1 By lint

| Lint | Count |
|---|---:|
| `result_large_err` (function returns) | 271 |
| `result_large_err` (closure returns) | 7 |
| `too_many_arguments` | 3 |
| `needless_borrow` | 2 |
| `manual_is_multiple_of` | 2 |
| `collapsible_if` | 1 |
| `needless_lifetimes` | 1 |
| `mem_replace_with_default` | 1 |
| `needless_bool` | 1 |
| `format_in_format_args` | 1 |
| `manual_div_ceil` | 1 |
| `unnecessary_unwrap` | 1 |
| `derivable_impls` | 1 |
| `unnecessary_sort_by` | 1 |
| **Total** | **294** |

### 4.2 By file

| File | Count |
|---|---:|
| `src\nir.rs` | 59 |
| `src\parser.rs` | 56 |
| `src\cli.rs` | 54 |
| `src\wasm_backend.rs` | 36 |
| `src\mobile.rs` | 23 |
| `src\backend.rs` | 19 |
| `src\project.rs` | 11 |
| `src\vm.rs` | 10 |
| `src\lexer.rs` | 6 |
| `src\runtime.rs` | 6 |
| `src\hir.rs` | 4 |
| `src\devserver.rs` | 3 |
| `src\stdlib.rs` | 3 |
| `src\lib.rs` | 2 |
| `src\debugger.rs` | 1 |
| `src\dev.rs` | 1 |
| **Total** | **294** |

### 4.3 Classification

- **Phase 2-specific:** none remaining. Both prior findings were corrected.
- **Pre-existing backlog:** all 294 findings are outside the Phase 2 handler implementation. The dominant class is large error types (278 `result_large_err` findings), led by `CliError`-style APIs, plus a small set of local style/complexity lints.
- **CI impact:** the gate remains red under `-D warnings`. It must not be described as green.
- **Treatment:** separate, explicitly authorised work is still required. This task did not fix the backlog, refactor unrelated code, or add lint suppressions.

## 5. Security-risk status

The untested security risks recorded in `PROGRAMME_B_PHASE_2_VERIFICATION_REPORT.md` are unchanged: DB errors inside handlers, symlink-style handler path escape, cache bounding/eviction, handler timeout/cancellation, and JS/Rust backend parity. They remain **untested risks**, not confirmed vulnerabilities, and none has been silently closed.

## 6. Status after remediation

| Area | Status |
|---|---|
| PR-5 formatting | Fixed; `fmt --check` exits 0 |
| Phase 2 Clippy findings | Fixed; no remaining Phase 2 location |
| Full workspace regression | Green: 1,314 passed, 0 failed (serialized test threads) |
| CI Clippy gate | Still red on 294 pre-existing findings |
| Formal Phase 2 acceptance | **ACCEPTED WITH DOCUMENTED EXCEPTIONS** |
| Release / 1.0 readiness | Not claimed; no tag cut |
| Git mutations | None; no commit, stage, tag, push or branch operation |

**End state:** Phase 2 quality remediation is complete within the authorised scope. Functional and formatting gates are green; the CI Clippy gate remains red on an unrelated, accepted backlog. Formal Phase 2 acceptance was subsequently recorded as approved with documented exceptions; Phase 3 remains separately unauthorised.
