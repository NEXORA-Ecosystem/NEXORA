# Programme C1 V1 Final Security Acceptance Report

**Programme:** NEXORA Programme C | **Phase:** C1 | **Sub-programme:** V-1 execution-context propagation
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **HEAD:** `fe5bfd1bf729355328f381b7825aeb88fb530db0`
**Authority:** owner acceptance directives for V1-P1, V1-P2, V1-P3 and this final CI-preparation assignment
**Mode:** read-only inspection and reporting - no source, test or report was modified except by creating this report; no Git operation was performed.

---

## 1. Purpose

Consolidate the evidence for the V-1 remediation (V1-P1, V1-P2, V1-P3) into one acceptance record that separates what was implemented and locally verified from what remains unverified, and prepares the file list for an eventual owner-authorised commit and three-platform CI run.

## 2. Repository baseline and working-tree state

- Path `C:\xampp\htdocs\nxl`, branch `main`, HEAD `fe5bfd1`, matching the expected baseline at the time of writing; the branch was level with `origin/main`.
- Post-report update: the owner approved publication and the listed files were committed as `5f957c3f05132df90426923f02a56bb354784b5d` and pushed to `origin/main`.
- 12 tracked files modified, 17 untracked reports before this document (18 including it).
- No staged files; no Git operation was performed in this assignment.
- The latest CI run (`51188526469`, 7/7 jobs green) was for `fe5bfd1`, which **does not contain** the Programme C1/V1 changes. It is not evidence for this work.

## 3. Consolidated evidence by phase

| Phase | Change | Local evidence (Windows x86_64 MSVC) |
|---|---|---|
| V1-P1 | `ExecContext` snapshot + `ExecutionContextGuard::install`; `vm::spawn_call` propagates context to spawned VM threads | 6 new tests PASS; fmt/clippy/audit/release 0; workspace 1355 passed, 0 failed |
| V1-P2 | `concurrency::spawn` propagates context to its OS thread | 6 new tests PASS; existing `concurrency_tests` 9/9; fmt/clippy/audit/release 0; workspace 1361 passed, 0 failed |
| V1-P3 | NUF end-to-end tests, concurrent handlers, blocking-pool restoration | 4 new tests PASS (CLI comparison 5/5 repeats); `nuf_tests` 13/13; `concurrency_tests` 9/9; fmt/clippy/audit/release 0; workspace rerun 1365 passed, 0 failed |

Cumulative test growth: 1,332 (pre-C1) -> 1,349 (C1) -> 1,355 (P1) -> 1,361 (P2) -> 1,365 (P3).

## 4. Verification classification

### Implemented and locally verified
- CSPRNG session tokens with 128 bits of entropy.
- Session absolute/idle expiry, capacity bound, LRU eviction, expired-session rejection, concurrency-safe cleanup.
- HTTP body limit (413) and request timeout (504), configurable.
- Handler concurrency bound with 503 overload and permit ownership by the blocking task.
- SSRF address validation at connection time (strict handler vs relaxed CLI), IPv4-mapped IPv6 handling, no redirect following.
- Filesystem confinement FS-1 (handlers to project root, CLI relative to cwd, CLI absolute unchanged, `NXL_FS_STRICT` opt-in).
- Context propagation: VM spawn, `concurrency::spawn`, nested spawns, NUF handler end to end, blocking-pool restoration, concurrent strict requests.

### Cross-platform CI verified
- CI run `51411178335` (run #29), commit `5f957c3f05132df90426923f02a56bb354784b5d`, **attempt 3**, conclusion **success** (2026-12-23): all seven jobs passed - `test (macos-latest)` job `158879049679` (runner `1000000067`; `cargo test --workspace --no-fail-fast` success), `test (ubuntu-latest)` job `158879150644`, `test (windows-latest)` job `158879128339`, plus fmt, clippy, dependency-audit and release build.
- Attempts 1 and 2 were **not** green: the macOS job was cancelled while queued (never assigned a runner, no steps executed) because of macOS runner capacity, so the workflow conclusion was failure. Only attempt 3, in which the macOS test leg actually ran and passed, is accepted as cross-platform evidence.
- AC-15 is therefore **PASS at job level**; per-test log detail still requires authentication (job conclusions are public).

### Partially verified
- Filesystem end-to-end: `std::fs` is not callable from NXL at this baseline; context inheritance for it is mechanism-tested only.
- Different-root isolation: verified at thread level, not directly at NUF level.
- Timeout restoration: reasoned from guard semantics, not directly observed.
- Request-timeout cancellation: not implemented; a timed-out blocking task keeps running and holds its permit until it ends.

### Not verified
- macOS and Ubuntu execution of the Programme C1/V1 tests.
- External-library/FFI-created threads (outside the mechanism).
- Any claim of production readiness, release readiness or Programme B/C closure.

## 5. Accepted residual risks

1. FFI and external-library threads do not inherit the execution context.
2. Filesystem TOCTOU between check and use (symlink replacement).
3. Blocking VM work is not cancelled on timeout.
4. Sessions/users are in-memory; cookie attributes are written by applications, not the framework.
5. No rate limiting yet.
6. `std::http` has no TLS.
7. Capability sandbox (`security::Capabilities`) is still unenforced.
8. Pre-existing web-harness Windows close race (observed intermittently; not fixed).
9. Pre-existing `http_tests` port-reuse flake (observed once; not fixed).

## 6. Deferred security improvements

- C1-04 capability enforcement in the VM.
- C1-07 TLS for `std::http`.
- C2-01 PUT/PATCH/DELETE; C2-02 persistent sessions/users; C2-03 rate limiting.
- Wired `std::fs` (then end-to-end filesystem policy tests).
- Dedicated timeout-restoration and NUF different-root tests.
- Killing/cancelling blocking VM execution (architectural programme).
- Fixing the two pre-existing test flakes.

## 7. Report consistency check

- `PROGRAMME_C1_*` and `PROGRAMME_C1_V1_*` reports agree on cumulative counts (1349 / 1355 / 1361 / 1365) and on all being Windows-only.
- No report presents run `51188526469` as validation of the C1/V1 code; the only references state explicitly that it predates the changes.
- Every V1 acceptance record marks CI as NOT VERIFIED, and none claims cancellation of blocking work or full filesystem coverage.
- The owner's V1-P3 acceptance exceptions match the report's documented partials.

## 8. Proposed commit file list

If the owner later approves a commit, these are the files involved. No commit has been made.

### Source and test (8 files) - all within the approved C1 D5 + V1-D2 scope

| File | Phases | Purpose |
|---|---|---|
| `compiler/src/nuf.rs` | C1-01, C1-02, C1-05 | Session tokens/lifecycle, limits configuration, router layers |
| `compiler/src/web.rs` | C1-06 | Handler semaphore on `SiteContext` |
| `compiler/src/handler.rs` | C1-06, C1-03 | Owned permits/overload, handler policy guard |
| `compiler/src/stdlib.rs` | C1-03, V1-P3 | Execution policy, SSRF/FS enforcement, context tests |
| `compiler/src/vm.rs` | V1-P1 | Spawn context propagation |
| `compiler/src/concurrency.rs` | V1-P2 | `concurrency::spawn` context propagation |
| `compiler/tests/web_tests.rs` | C1-05, V1-P3 | Body limit and handler end-to-end tests |
| `compiler/tests/nuf_tests.rs` | C1-05 | Request timeout test |

### Reports already modified before Programme C (4 files) - not part of V1
`CI_REMEDIATION_FINAL_REPORT.md`, `CR7_MACOS_CI_ROOT_CAUSE_REPORT.md`, `CR8_MACOS_CI_LOG_AND_RECURRENCE_REPORT.md`, `CR9_MULTI_FILE_RUNTIME_PARITY_REMEDIATION_REPORT.md` - in-place CR.6-CR.9 evidence updates. They are unrelated to V1 and should be included only if the owner intends to publish the whole working tree.

### New reports (17 before this document, 18 with it)
- Programme C planning (7): `PROGRAMME_C_MASTER_ASSESSMENT_REPORT.md`, `PROGRAMME_C_TECHNICAL_ARCHITECTURE_REVIEW.md`, `PROGRAMME_C_IMPLEMENTATION_ROADMAP.md`, `PROGRAMME_C_WORKSTREAM_DEPENDENCY_MATRIX.md`, `PROGRAMME_C_SECURITY_AND_RISK_REGISTER.md`, `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md`, `PROGRAMME_C_PHASE_1_PROPOSAL.md`.
- C1 records (6): `PROGRAMME_C1_OWNER_DECISION_AND_SCOPE_APPROVAL.md`, `PROGRAMME_C1_IMPLEMENTATION_REPORT.md`, `PROGRAMME_C1_SECURITY_REMEDIATION_REPORT.md`, `PROGRAMME_C1_TEST_AND_VALIDATION_REPORT.md`, `PROGRAMME_C1_ACCEPTANCE_REPORT.md`, `PROGRAMME_C1_POST_IMPLEMENTATION_SECURITY_VERIFICATION.md`.
- V-1 records (4): `PROGRAMME_C1_V1_SECURITY_REMEDIATION_PROPOSAL.md`, `PROGRAMME_C1_V1_P1_REMEDIATION_REPORT.md`, `PROGRAMME_C1_V1_P2_REMEDIATION_REPORT.md`, `PROGRAMME_C1_V1_P3_REMEDIATION_REPORT.md`.
- This document (1).

## 9. Unexpected or unrelated changes

None found. Every tracked modification is either an approved C1/V1 source or test change, or a pre-existing CR report update from earlier programme work. No dependency, lockfile, workflow or out-of-scope source file changed.

## 10. Consistency with the owner's acceptance

The owner accepted V1-P1/V1-P2/V1-P3 with documented exceptions; this report records exactly those exceptions (section 4 partials and section 5 risks) and adds no unsupported claim.

## 11. Disposition

**V1 ACCEPTED - CROSS-PLATFORM CI VERIFIED (run `51411178335`, attempt 3, commit `5f957c3`).**

The workflow passed all seven jobs on Ubuntu, Windows and macOS. The two earlier attempts were not green (the macOS job was cancelled while queued and never executed) and are recorded as such; only attempt 3, where the macOS test leg actually ran and passed, is accepted. Programme C2 remains unauthorised, and no production certification is claimed.
