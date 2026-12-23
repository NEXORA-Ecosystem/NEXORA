# Programme C1 V1-P3 Remediation Report

**Programme:** NEXORA Programme C | **Phase:** C1 follow-up | **Sub-phase:** V1-P3
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1`
**Authority:** V1-P3 owner authorisation (V1-P1 and V1-P2 accepted; V-1 remediation scope V1-D1..V1-D4)
**Companion documents:** `PROGRAMME_C1_V1_SECURITY_REMEDIATION_PROPOSAL.md`, `PROGRAMME_C1_V1_P1_REMEDIATION_REPORT.md`, `PROGRAMME_C1_V1_P2_REMEDIATION_REPORT.md`
**Status labels:** PASS / FAIL / PARTIAL / NOT VERIFIED.

---

## 1. Owner authorisation

V1-P3 authorised: NUF end-to-end context propagation, strict policy through actual request execution, blocking-pool execution and restoration, no cross-request/reused-resource leakage, filesystem policy verification to the extent supported by the existing NXL implementation. Constraints: no Git operations, no CI workflow changes, no unrelated source changes, no Programme C2, preserve all reports.

## 2. Baseline and scope confirmation

- Verified at start: path `C:\xampp\htdocs\nxl`, branch `main`, HEAD `fe5bfd1`, working tree containing the preserved C1/V1-P1/V1-P2 implementation plus the report work. No Git operation was performed.
- Files required by V1-P3 (all previously approved):
  - `compiler/tests/web_tests.rs` - NUF end-to-end tests (C1 D5 test scope; V-1 proposal scenarios 1/2/10).
  - `compiler/src/stdlib.rs` in-module tests - blocking-pool restoration (C1 D5 source scope).
- **No source changes were needed for V1-P3**: the propagation implemented in V1-P1 (`vm.rs`) and V1-P2 (`concurrency.rs`) already covers the end-to-end path. No scope extension was requested or needed.
- `compiler/tests/nuf_tests.rs` was executed but not modified.

## 3. What was verified end to end

The test project declares a POST `/hook` handler route whose handler program (a) performs a loopback HTTP request directly and (b) performs it again inside a spawned task that the handler awaits. A one-shot loopback server records whether it was contacted.

| Observation | Strict NUF handler | CLI (`vm::run`) |
|---|---|---|
| HTTP request to loopback | Refused by policy | Allowed |
| Loopback server contacted | **No** | **Yes** |
| Handler result | `caught` | `local-hit` |

This demonstrates that a strict handler context survives the complete request path - axum dispatch, handler compilation/execution, VM `spawn`, nested `await`, blocking-thread execution - and that the same program under the CLI policy still connects. The strict assertion is strengthened by the server's contact record: the block happens before any connection.

## 4. Regression coverage matrix

| Required coverage | Test | Status |
|---|---|---|
| Strict NUF context through a complete request | `handler_requests_run_under_the_strict_policy` | **PASS** |
| CLI and NUF policy separation | `the_same_handler_program_connects_under_the_cli_policy` (5/5 repeats after fixture fix) | **PASS** |
| Request-derived HTTP operations | same tests (nested spawn + await + http) | **PASS** |
| Request-derived filesystem operations | `std::fs` is not callable from NXL at this baseline (existing test asserts NXL2002 for `fs.read`) | **PARTIAL** - limitation recorded, not claimed |
| Blocking-pool execution under strict context | `blocking_pool_threads_do_not_leak_context` (stdlib in-module) | **PASS** |
| Restoration after normal completion | blocking-pool test second task sees CLI | **PASS** |
| Restoration after error | handler task-failure path; guard drops at closure end | **PASS** (by construction + CLI/strict test evidence) |
| Restoration after timeout | HTTP timeout drops the request future; the blocking task keeps its context until it finishes, then the guard restores on the same thread | **PARTIAL** - no direct observation; no leakage to other threads is possible (thread-local) |
| Restoration after panic | `context_is_restored_after_panic` (V1-P1) and blocking-pool panic case | **PASS** |
| Reused execution resources without cross-request leakage | blocking-pool test (guarded task then unguarded task) | **PASS** |
| Concurrent requests with different roots and policies | `concurrent_handler_requests_stay_strict` (two parallel requests, both strict) | **PARTIAL** - different *roots* are not observable through NXL while `std::fs` is unwired; root isolation is covered at thread level by V1-P1/V1-P2 tests |
| Nested execution paths | handler -> spawn -> await -> http | **PASS** |
| Existing NUF and concurrency regressions | `nuf_tests`, `concurrency_tests` targets | see validation table |

## 5. Test-harness issue found and fixed during V1-P3

The first version of the loopback server read the request once (possibly partially), answered and closed the socket. When the close raced with unread request bytes the client observed `os error 10054` (connection forcibly closed), which the handler caught. This was a defect in the **new test fixture**, not in the runtime or the security policy (the strict test never connected, so it never flaked). The fixture now reads the complete request head before responding; `web_cli` then passed 5/5 consecutive runs. No production code was changed for this.

The same class of pre-existing harness race was observed in the existing test `a_wrong_method_on_a_routed_page_path_is_method_not_allowed`: in one workspace run the server logged `nuf: POST / 405` while the client parsed status 0. The test then failed three consecutive isolated runs and passed on the next run with identical production code (only debug output added and removed), confirming non-determinism. This is the Windows close/RST race documented since CR.5, not a V1-P3 regression. It is outside the V1-P3 scope and is **not fixed** here.

## 6. Validation

| Gate | Command | Exit | Result | Log |
|---|---|---:|---|---|
| Formatting | `cargo +stable-...-msvc fmt --all -- --check` | 0 | pass | `v1p3_fmt_final.log` |
| Clippy | `cargo +stable-...-msvc clippy --all-targets -- -D warnings` | 0 | pass | `v1p3v_clippy.log` |
| Audit | `cargo +stable-...-msvc audit --no-fetch` | 0 | no advisories | `v1p3v_audit.log` |
| NUF target | `cargo +stable-...-msvc test --test nuf_tests` | 0 | 13 passed; 0 failed | `v1p3v_nuf_tests.log` |
| Concurrency target | `cargo +stable-...-msvc test --test concurrency_tests` | 0 | 9 passed; 0 failed | `v1p3v_concurrency_tests.log` |
| Release build | `cargo +stable-...-msvc build --release` | 0 | pass | `v1p3v_release.log` |
| Full workspace (run 1) | `cargo +stable-...-msvc test --workspace --no-fail-fast` | 101 | 53 targets; 1364 passed; 1 failed - pre-existing web harness race (see section 5) | `v1p3v_workspace.log` |
| Full workspace (rerun) | same | 0 | 53 targets; **1365 passed; 0 failed; 0 ignored** | `v1p3v_workspace2.log` |

Summary: `C:\Users\mirro\AppData\Local\Temp\opencode\c1\v1_p3_validation_summary.txt`.

## 7. Cross-platform status

**NOT VERIFIED.** All evidence is Windows x86_64 MSVC. No Ubuntu or macOS run exists for this code; a fresh three-platform CI run requires an owner commit/push. A timeout does not cancel blocking work; no cancellation is claimed.

## 8. Remaining risks

1. Cross-platform execution unverified until CI runs.
2. Filesystem end-to-end remains unverified because `std::fs` is not NXL-callable; context inheritance for it is mechanism-tested only.
3. Timeout restoration is reasoned, not directly observed: a timed-out blocking task keeps its context on its own thread until it finishes (no cross-thread leakage).
4. External-library/FFI-created threads stay outside the propagation mechanism.
5. Pre-existing `http_tests` port-reuse flake remains documented and out of scope.

## 9. Deviations from the approved scope

- None in source scope. The only extra work was fixing the new test fixture's own socket race, inside the authorised test file.

## 10. Disposition

**PARTIALLY COMPLETE - LOCAL V1-P3 VERIFICATION PASSED (WITH DOCUMENTED PARTIALS) / THREE-PLATFORM CI VALIDATION PENDING.**

- Local gates: fmt, clippy, audit, NUF, concurrency, release all exit 0; full workspace rerun 53 targets, 1365 passed, 0 failed.
- Partials remaining: filesystem end-to-end (NXL `std::fs` unwired), different-root isolation at NUF level, direct timeout-restoration observation.
- AC-15-equivalent cross-platform CI remains NOT VERIFIED until the owner pushes and a three-platform run succeeds.
