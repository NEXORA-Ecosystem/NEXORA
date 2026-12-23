# Programme C1 V1-P2 Remediation Report

**Programme:** NEXORA Programme C | **Phase:** C1 follow-up | **Sub-phase:** V1-P2
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1bf729355328f381b7825aeb88fb530db0`
**Authority:** V1-P2 owner authorisation (V1-D1/V1-D2/V1-D3/V1-D4 previously approved; V1-P3 not authorised)
**Companion documents:** `PROGRAMME_C1_V1_SECURITY_REMEDIATION_PROPOSAL.md`, `PROGRAMME_C1_V1_P1_REMEDIATION_REPORT.md`
**Labels:** PASS / FAIL / NOT VERIFIED; CONFIRMED / INFERRED.

---

## 1. Baseline

- Path `C:\xampp\htdocs\nxl`, branch `main`, HEAD `fe5bfd1` (re-verified at V1-P2 start; matches the V1-P1 baseline).
- Preserved working-tree work: C1 sources and tests, V1-P1 sources and tests, and all Programme C/CR reports. No Git operation was performed (read-only `status`, `rev-parse`, `log` only).
- Toolchain: rustc/cargo 1.100.0, `stable-x86_64-pc-windows-msvc`; Node.js v26.13.1; Windows host.

## 2. Files changed (V1-P2)

| File | Type | Change |
|---|---|---|
| `compiler/src/concurrency.rs` | Source + in-module tests | `spawn` captures `ExecContext::current()` and installs it in the child thread; new `context_tests` module (6 tests) |

No other source or test file was modified. `compiler/tests/concurrency_tests.rs` was left untouched and executed as API-compatibility evidence. `vm.rs`, `stdlib.rs`, `handler.rs`, `nuf.rs`, `web.rs` were not touched in V1-P2.

## 3. Context propagation design

- **Capture (parent):** `crate::stdlib::ExecContext::current()` snapshots the thread-local policy and filesystem root before `thread::Builder::spawn`.
- **Install (child):** the closure first creates `ExecutionContextGuard::install(context)`, which saves the child thread's previous state and sets the parent's. `f()` runs only afterwards.
- **Restore:** the guard's `Drop` restores the previous state on normal completion, early return, error (via `?`/unwind) and panic (unwinding runs destructors). A panicking task is still reported as `Err` by `Task::join` (`concurrency.rs` join maps the join error to `NXL10001`).
- **Nesting:** a nested `spawn` inside the child captures the child's context (which is the inherited one), so propagation is recursive by construction.
- **Isolation:** contexts live per thread; concurrent handlers never share a thread-local value, so no cross-handler leakage is possible.
- **Reuse of the V1-P1 mechanism:** no competing security-context type was introduced; the same `ExecContext`/`ExecutionContextGuard` pair is used.

## 4. Regression test evidence

All in `compiler/src/concurrency.rs` (`mod context_tests`); run with `cargo test --lib context_tests` -> **15 passed; 0 failed** overall for the filter, of which the six new tests are:

| Test | Requirement covered | Result |
|---|---|---|
| `strict_context_is_inherited_by_spawned_tasks` | Strict NUF policy inherited; parent restored | PASS |
| `cli_context_is_inherited_by_spawned_tasks` | CLI policy preserved | PASS |
| `nested_spawns_keep_the_context` | Nested spawn inheritance | PASS |
| `concurrent_tasks_keep_their_own_contexts` | Two different roots stay isolated | PASS |
| `panic_in_a_task_is_reported_and_following_tasks_are_unaffected` | Panic surfaces as `Err`; no leakage afterwards | PASS |
| `sequential_tasks_do_not_leak_context` | Later tasks do not inherit a finished task's root | PASS |

Filesystem-root inheritance is asserted in the strict, nested and concurrent tests via `ExecContext::current().fs_root()`. The intentional panic line in the panic test is expected output, not a failure.

## 5. API compatibility

- `spawn<F, T>(name, f) -> Task<T>` signature unchanged; `Task`, `TaskGroup`, channels, actor and barrier APIs unchanged.
- The only behavioural difference: NXL/Rust code executed in spawned tasks now sees the parent's security context instead of defaults. For CLI contexts that is the same effective policy as before; for strict contexts it is the intended restriction.
- `cargo test --test concurrency_tests` executed against the existing suite: see validation table.

## 6. Validation

| Gate | Command | Exit | Result | Log |
|---|---|---:|---|---|
| Formatting | `cargo +stable-...-msvc fmt --all -- --check` | 0 | pass | `v1p2_fmt_check.log` |
| Clippy | `cargo +stable-...-msvc clippy --all-targets -- -D warnings` | 0 | pass | `v1p2_clippy.log` |
| Audit | `cargo +stable-...-msvc audit --no-fetch` | 0 | no advisories | `v1p2_audit.log` |
| Existing concurrency tests | `cargo +stable-...-msvc test --test concurrency_tests` | 0 | 9 passed; 0 failed | `v1p2_concurrency_tests.log` |
| Release build | `cargo +stable-...-msvc build --release` | 0 | pass | `v1p2_release.log` |
| Full workspace | `cargo +stable-...-msvc test --workspace --no-fail-fast` | 0 | 53 targets; **1361 passed; 0 failed; 0 ignored** | `v1p2_workspace.log` |

Summary file: `C:\Users\mirro\AppData\Local\Temp\opencode\c1\v1_p2_validation_summary.txt`.

## 7. Acceptance matrix

| ID | Criterion | Status | Note |
|---|---|---|---|
| P2-1 | Strict NUF context inherited by `concurrency::spawn` | **PASS** | `strict_context_is_inherited_by_spawned_tasks` |
| P2-2 | Filesystem-root inheritance | **PASS** | asserted in strict/nested/concurrent tests |
| P2-3 | CLI context inheritance | **PASS** | `cli_context_is_inherited_by_spawned_tasks` |
| P2-4 | Nested concurrency spawns | **PASS** | `nested_spawns_keep_the_context` |
| P2-5 | Concurrent handlers with different contexts | **PASS** (thread-level) | NUF-level e2e remains V1-P3 |
| P2-6 | Panic and restoration | **PASS** | panic test + V1-P1 guard tests |
| P2-7 | No context leakage between sequential tasks | **PASS** | `sequential_tasks_do_not_leak_context` |
| P2-8 | Existing concurrency API compatibility | **PASS** | `concurrency_tests` target: 9 passed; 0 failed, unmodified |
| P2-9 | fmt, clippy, audit, release, workspace green | **PASS** (local) | fmt/clippy/audit/release exit 0; workspace 1361 passed; 0 failed |
| P2-10 | Fresh Ubuntu/Windows/macOS CI | **NOT VERIFIED** | requires owner commit/push |

## 8. Remaining risks

1. Cross-platform behaviour is not verified until CI runs on this code.
2. Threads created by FFI or external libraries remain outside the propagation mechanism.
3. `std::fs` is not NXL-callable at this baseline, so filesystem inheritance remains mechanism-level for NXL code.
4. NUF end-to-end propagation and blocking-pool reuse verification remain V1-P3 items.
5. Pre-existing `http_tests` port-reuse flake remains documented (observed once in V1-P1; not reproduced in reruns).
6. TOCTOU and non-cancellable blocking work remain as documented in C1.

## 9. Unverified behaviour

- macOS and Ubuntu execution of these tests (no local environments; no CI run).
- NUF-level end-to-end inheritance (V1-P3).
- Blocking-pool thread reuse (V1-P3).

## 10. Scope compliance

V1-P2 only. V1-P3 was not started; no Git operation was performed; nothing was published. V1-P2 completion does not constitute full V-1 closure or production certification.
