# Programme C1 V1-P1 Remediation Report

**Programme:** NEXORA Programme C | **Phase:** C1 follow-up | **Sub-phase:** V1-P1
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1`
**Authority:** V1-D1..V1-D5 owner decisions (V1-P1 only)
**Companion documents:** `PROGRAMME_C1_V1_SECURITY_REMEDIATION_PROPOSAL.md`, `PROGRAMME_C1_POST_IMPLEMENTATION_SECURITY_VERIFICATION.md`
**Labels:** PASS / FAIL / NOT VERIFIED; CONFIRMED / INFERRED.

---

## 1. Owner decision record

| ID | Decision | Status |
|---|---|---|
| V1-D1 | Approve V-1 remediation (High priority preserved) | APPROVED |
| V1-D2 | Extend scope to `compiler/src/vm.rs`, `compiler/src/concurrency.rs` and the identified regression test files | APPROVED |
| V1-D3 | Adopt the additive shared `ExecContext` abstraction | APPROVED |
| V1-D4 | Every spawned NXL task inherits the parent's effective context; no silent strict-to-CLI downgrade; safe restoration after completion, errors, early returns and panics | APPROVED |
| V1-D5 | Authorise **V1-P1 only**; V1-P2 (`concurrency.rs`) and V1-P3 are NOT authorised | RECORDED |

## 2. Baseline integrity

- Path `C:\xampp\htdocs\nxl`, branch `main`, HEAD `fe5bfd1bf729355328f381b7825aeb88fb530db0` (matches the expected baseline).
- Preserved working-tree work: the four modified CR reports, the C1 implementation changes and all Programme C documents. Nothing was staged, committed, stashed or reset; no Git operation was performed.
- No files outside the approved V1-D2 extension were touched.

## 3. V1-P1 tasks

1. Add `ExecContext` (policy + filesystem root snapshot) with `current()`.
2. Add `ExecutionContextGuard::install(context)` with save/restore on drop.
3. Capture the context in `Vm::spawn_call` before creating the OS thread and install it in the child VM thread.
4. Regression tests for inheritance, nesting, panic restoration, concurrent isolation and VM-level spawn propagation.

## 4. Files changed (V1-P1)

| File | Authorised by | Change |
|---|---|---|
| `compiler/src/stdlib.rs` | D5 (Programme C1) | `ExecContext`, `ExecutionContextGuard::install`; `for_handler`/`strict` now delegate to `install`; new `v1_context_tests` module (6 tests) |
| `compiler/src/vm.rs` | V1-D2 extension | `spawn_call` captures `ExecContext::current()` and installs it in the spawned thread before any NXL code runs |

No other file changed. `concurrency.rs` was **not** modified: it belongs to V1-P2, which is not authorised. The `concurrency::spawn` path therefore remains unpropagated and V-1 is only partially remediated (documented in section 9).

## 5. Implementation

- Context is captured in the parent VM thread at the spawn site (`vm.rs::spawn_call`), moved into the child closure and installed with a guard that restores the thread's previous state on drop, including during unwind.
- The child VM, its nested spawns, and any stdlib operation it performs all read the inherited context.
- CLI execution has the default context, so the propagation is a no-op there; strict handler execution now carries Strict + project root into spawned tasks.

## 6. Tests added

| Test | Asserts | Result |
|---|---|---|
| `spawned_threads_inherit_the_strict_context` | Child sees Strict, refuses `../` and absolute paths outside the root, sees the parent root; parent unaffected afterwards | PASS |
| `nested_spawned_threads_keep_the_context` | Depth-2 thread keeps policy and root | PASS |
| `context_is_restored_after_panic` | Guard restores the CLI context while unwinding | PASS |
| `concurrent_contexts_stay_isolated` | Two concurrent roots never leak into each other's child threads | PASS |
| `nxl_spawned_tasks_inherit_the_handler_policy` | Real VM `spawn` + `std.http` to a closed loopback port: CLI context fails with a connect error; strict handler context fails with a policy block | PASS |
| `nested_nxl_spawned_tasks_inherit_the_handler_policy` | Nested VM spawn keeps the strict policy (child awaits its task so the failure propagates) | PASS |

Focused run: `cargo test --lib v1_context_tests` -> 6 passed, 0 failed (`v1_p1_tests2.log`).

## 7. Full validation (Windows x86_64 MSVC)

| Gate | Command | Exit | Result | Log |
|---|---|---:|---|---|
| Formatting | `cargo +stable-...-msvc fmt --all -- --check` | 0 | pass | `v1p1_fmt_check.log` |
| Clippy | `cargo +stable-...-msvc clippy --all-targets -- -D warnings` | 0 | pass | `v1p1_clippy.log` |
| Audit | `cargo +stable-...-msvc audit --no-fetch` | 0 | no advisories | `v1p1_audit.log` |
| Release build | `cargo +stable-...-msvc build --release` | 0 | pass | `v1p1_release.log` |
| Workspace run 1 | `cargo +stable-...-msvc test --workspace --no-fail-fast` | 101 | 53 targets; 1353 passed; **2 failed** - both in `http_tests`, see below | `v1p1_workspace.log` |
| Workspace rerun | `cargo +stable-...-msvc test --workspace --no-fail-fast` | 0 | 53 targets; **1355 passed; 0 failed; 0 ignored** | `v1p1_workspace_rerun.log` |

**Analysis of the two workspace failures (not caused by V1-P1):**

- `http_connection_failure_is_reported_with_nxl11012` expected a connect failure to a just-dropped port but received `200` with body `"no length announced"` - the body of another test's server fixture. The dropped ephemeral port was rebound by a parallel test's listener.
- `http_body_without_content_length_reads_to_eof` failed with `os error 10054` (connection forcibly closed) - the other side of the same port-reuse race.
- `cargo test --test http_tests` re-run three times: 16/16 passed each time (`http_rerun_1..3.log`).
- Neither `http_tests.rs` nor any HTTP code was changed by V1-P1; this is a pre-existing cross-test port race in the test harness, newly observed. It is outside the V1-P1 file scope and is not fixed here.

## 8. Acceptance criteria

| ID | Criterion | Status | Note |
|---|---|---|---|
| AC-V1-1 | Spawned task inside a strict handler performs fs/http under strict policy and handler root | **PARTIAL**: HTTP PASS; FS end-to-end NOT VERIFIED | `std::fs` is not wired into NXL at this baseline (existing test asserts NXL2002 for `fs.read`); fs inheritance is covered at the Rust API level |
| AC-V1-2 | Nested spawns keep the policy | **PASS** | Rust-level and VM-level nested tests |
| AC-V1-3 | Concurrent handlers with different roots stay isolated | **PASS** at thread level; NUF-level NOT VERIFIED | NUF e2e is V1-P3 (not authorised) |
| AC-V1-4 | Policy restored after task and blocking-thread reuse | **PASS** for guard restoration incl. panic; blocking-pool reuse NOT VERIFIED | Explicit reuse test is V1-P3 |
| AC-V1-5 | CLI behaviour unchanged | **PASS** | Existing CLI tests + explicit CLI assertion in the new VM test |
| AC-V1-6 | fmt, clippy, audit, release, workspace green; fresh 3-OS CI green | **Local: PASS** (fmt/clippy/audit/release 0; workspace rerun 1355/0) **CI: NOT VERIFIED** | No CI run exists for this code; owner push required |
| AC-V1-7 | No test weakened, skipped or retried | **PASS** | Only tests added |

## 9. Remaining risks

1. `concurrency::spawn` (TaskGroup path) still does not propagate the context - by design of the V1-P1 limit; V1-P2 is not authorised.
2. `std::fs` is not NXL-callable at this baseline, so the filesystem half of V-1 is not currently reachable from NXL; the inheritance mechanism is ready for when it is wired.
3. Threads created by FFI or external libraries remain outside the mechanism.
4. Pre-existing `http_tests` port-reuse flake (observed once; not reproducible in 3 reruns) - candidate for a future fix, outside this scope.
5. TOCTOU and non-cancellable blocking work remain as documented in C1.

## 10. Cross-platform verification

NOT VERIFIED. All results are Windows x86_64 MSVC only. No Ubuntu or macOS run exists for this code; CI validation requires an owner commit/push.

## 11. Scope compliance

V1-P1 only. V1-P2 (`concurrency.rs`) and V1-P3 (NUF-level scenarios, docs) were not started. No Git operation was performed, and no publication is requested.

## 12. Owner acceptance

| Item | Status |
|---|---|
| V1-P1 accepted | PENDING |
| Authorise V1-P2 | PENDING |
| Authorise V1-P3 | PENDING |
| Authorise commit/push for CI | PENDING |
