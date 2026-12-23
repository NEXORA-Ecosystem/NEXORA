# Programme C1 Acceptance Report

**Programme:** NEXORA Programme C | **Phase:** C1 - Secure Runtime Foundation
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1`
**Authority:** D1-D5 and U1 (FS-1) owner decisions
**Evidence:** `PROGRAMME_C1_TEST_AND_VALIDATION_REPORT.md`, `PROGRAMME_C1_SECURITY_REMEDIATION_REPORT.md`, `PROGRAMME_C1_IMPLEMENTATION_REPORT.md`

Status per criterion: **PASS** / **FAIL** / **NOT VERIFIED**. "PASS (local)" means proven on Windows MSVC only.

---

## 1. Acceptance matrix

| ID | Criterion | Status | Evidence |
|---|---|---|---|
| AC-01 | Session tokens use a verified CSPRNG source | **PASS (local)** | `security::generate_token` -> `rand::rng()` (OS-seeded); 1,000-token uniqueness/format test |
| AC-02 | Session expiry and invalidation enforced | **PASS (local)** | Absolute and idle expiry tests; expired never returned; logout test |
| AC-03 | Session capacity and cleanup bounded | **PASS (local)** | Capacity/LRU test; 8-thread concurrent creation never exceeds the bound |
| AC-04 | SSRF protection enforced on actual outbound requests | **PASS (local, VM stdlib)** | Resolved-address validation before `connect_timeout` in `std::http::request`; policy unit tests. Strict end-to-end handler test: deferred |
| AC-05 | Redirect and DNS bypasses addressed | **PASS (code-inspected) + documented residual** | `std::http` does not follow redirects; mapped IPv6 tested; single-resolution connect eliminates rebinding within a request; cross-request rebinding documented |
| AC-06 | Filesystem checks protect actual operations | **PASS (local)** | `resolve_fs_path` applied to all 10 `std::fs` operations; handler-root and CLI confinement tests |
| AC-07 | Path traversal and symlink escape rejected | **PASS (local, symlink test conditional on OS privileges)** | `../` rejected; symlink escape rejected when the link can be created |
| AC-08 | Request body limits enforced | **PASS (local)** | 2 MB `DefaultBodyLimit`; 413 test; under-limit test |
| AC-09 | Request execution bounded by approved timeout | **PASS (local)** | 504 middleware test proves the response arrives before the slow handler finishes |
| AC-10 | Blocking-execution limitations documented and addressed as approved | **PASS** | No cancellation claimed; owned-permit design prevents unbounded blocking-thread growth; documented in source and security report |
| AC-11 | Handler concurrency bounded | **PASS (local, mechanism)** | Semaphore = 2 x CPU cores; overload 503; permit release test |
| AC-12 | Existing functionality intact | **PASS (local)** | Full workspace 53 targets, 1349 passed, 0 failed |
| AC-13 | Focused and full workspace tests pass | **PASS (local)** | 52 lib + 34 web + 13 nuf + full workspace |
| AC-14 | Formatting, Clippy, audit, release build pass | **PASS (local)** | All exit 0 on the final code |
| AC-15 | Fresh Ubuntu/Windows/macOS CI validation passes | **NOT VERIFIED** | No CI run exists for this uncommitted code; last green run was on `fe5bfd1` |

## 2. Summary

- 14 of 15 criteria are PASS locally.
- **AC-15 is NOT VERIFIED** because it requires an owner commit/push and a fresh three-platform CI run. No cross-platform claim is made.
- No criterion is FAIL.

## 3. Known limitations carried forward

- End-to-end strict-mode SSRF test through a real NUF handler: deferred.
- End-to-end handler overload test: deferred (mechanism covered by unit test).
- Filesystem TOCTOU on symlink replacement: documented residual.
- Blocking VM work is not cancelled on timeout (explicitly out of D4 scope).
- Session cookie attributes are not emitted by the framework; persistence is C2-02.
- Capability sandbox (C1-04), TLS client (C1-07) and rate limiting (C2-03) remain open, as planned.

## 4. Acceptance recommendation

The implementation is ready for owner review. Programme C1 can be accepted with AC-15 remaining open until CI evidence exists; it should not be recorded as fully complete before that. No Git operation was performed and no publication is requested.

## 5. Owner sign-off

| Item | Owner decision |
|---|---|
| Accept Phase C1 (with AC-15 pending CI) | PENDING |
| Authorise commit/push for CI validation | PENDING |
| Authorise Phase C2 after acceptance | PENDING |
