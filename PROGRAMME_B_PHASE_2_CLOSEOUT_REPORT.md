# Programme B — Phase 2 Closeout Report

**Task:** Closeout and production-readiness synchronisation (verification and documentation only)
**Date:** 2026-11-26
**Repository:** local working copy at `C:\xampp\htdocs\nxl`
**Acceptance status:** NOT ACCEPTED — no owner approval artefact was found. Pending owner review of this report.

---

## 1. Baseline gate (passed)

Read-only Git and filesystem checks were run before any deliverable was written.

| Check | Command / method | Observed result |
|---|---|---|
| HEAD | `git -c safe.directory=C:/xampp/htdocs/nxl rev-parse HEAD` | `2203d916c4874e8bda020d1e089ee4cbc3a9493c` |
| Parent | `git -c safe.directory=C:/xampp/htdocs/nxl rev-parse HEAD^` | `2a7f65b29dc0e3367a7bbe107beebea0997a25e8` |
| HEAD metadata | `git log -1 --format='%H%n%ad%n%s' --date=iso-strict` | `Update NEXORA`, `2026-11-16T03:00:12+01:00` |
| Working tree | `git status --short` | empty (0 entries) — clean |
| Expected files | `Test-Path` on 10 named paths | all True |

Expected files confirmed present: `compiler/src/handler.rs`, `compiler/tests/phase_2_handler_tests.rs`, `docs/20-web-applications.md`, `examples/api/handlers/{list,get_one,create}.nxl`, `PROGRAMME_B_PHASE_1_IMPLEMENTATION_REPORT.md`, `PROGRAMME_B_PHASE_1_P1_4_REPORT.md`, `PROGRAMME_B_PHASE_1_P1_5_REPORT.md`, `PRODUCTION_READINESS.md`.

The baseline matched the supplied context. No discrepancy was found, so work proceeded.

## 2. Environment and observed commands

Cargo, rustc, Python and Node are installed but the Rust binaries are **not on the shell PATH**. Cargo was invoked by absolute path (`C:\Users\mirro\.cargo\bin\cargo.exe`); versions: cargo 1.100.0, rustc 1.100.0. Python 3.15.2 and Node 26.13.1 are available.

All workspace commands were run from `C:\xampp\htdocs\nxl\compiler` (the package directory; the repository has no root workspace manifest).

| # | Command (exact) | Exit code | Observed result |
|---|---|---|---|
| 1 | `cargo fmt --all -- --check` | **1** | FAIL — rustfmt diffs in five Phase 2 files (§5) |
| 2 | `cargo clippy --all-targets -- -D warnings` | **101** | BUILD FAILED — `error: error calling dlltool 'dlltool.exe': program not found` in `windows-sys` |
| 3 | same, with toolchain self-contained bin added to process PATH | **101** | BUILD FAILED — `dlltool could not create import library ... CreateProcess` for `kernel32.dll` / `ntdll.dll` in `windows-sys` |
| 4 | `cargo test --workspace --no-fail-fast` | **101** | BUILD FAILED — same `dlltool ... CreateProcess` error; no test binary ran |

**Observed test evidence:** 0 test cases executed, 0 passed, 0 failed, 0 ignored, 0 filtered. Compilation stopped in dependency `windows-sys` before test discovery. No individual test result is inferred from these exit codes. The 1,289 passed / 49-of-50 targets figures in the Phase 1 report remain **inherited, not verified here**.

**Root cause of the environment block:** the only installed toolchain is `stable-x86_64-pc-windows-gnu`. Its self-contained bin contains `dlltool.exe`, `ld.exe` and `x86_64-w64-mingw32-gcc.exe`, but no `as.exe` assembler exists anywhere on the host, so dlltool cannot create import libraries. Fixing this requires installing MinGW binutils — out of scope for this closeout, so it is recorded as environment-blocked.

**Formatting is not environment-blocked:** `cargo fmt` ran successfully and reported genuine diffs.

## 3. Phase 2 implementation map (inspected)

| Capability | Implementation path | Test evidence (source inspected) |
|---|---|---|
| Route declaration `handler = <file>` | `compiler/src/web.rs`: `Route::handler`, manifest parsing (line ~224), validation (lines 268–299) | `a_route_with_both_page_and_handler_is_rejected`, `a_handler_path_that_escapes_the_project_is_rejected`, `a_handler_that_is_not_nxl_is_rejected`, `validate_on_a_handler_route_is_rejected` |
| Request as VM map | `compiler/src/handler.rs::nxl_request` (method, path, params, query, headers, cookies, body) | `route_parameter_query_header_and_cookie_reach_the_handler`, `a_json_body_reaches_the_handler` |
| Compile-once cache | `compiler/src/handler.rs::cached_handler` + `SiteContext::handler_programs` (`web.rs` ~535) | `a_handler_that_does_not_compile_returns_a_bare_500`, `the_server_binds_and_serves_other_routes_when_a_handler_cannot_compile` |
| Per-request execution | `compiler/src/vm.rs::execute_handler`, invoked in `spawn_blocking` by `handler.rs::respond` | `a_handler_route_answers_a_real_http_request` |
| Response conversion | `compiler/src/handler.rs::response_from_value` (status/body/headers, default `text/plain`) | `a_non_map_return_returns_a_bare_500`, `an_out_of_range_status_returns_a_bare_500`, `an_unknown_response_key_returns_a_bare_500` |
| Error safety | bare 500 + stderr logging in `handler.rs::respond` | `an_exception_inside_the_handler_returns_a_bare_500`, `a_handler_fault_never_leaks_its_message`, `a_missing_handler_file_returns_a_bare_500`, `a_handler_without_the_handler_function_returns_a_bare_500` |
| Handler-owned validation | NXL `try`/`catch` inside handler | `the_handler_can_answer_with_its_own_status_and_error_body` |
| Database-backed API over real HTTP | `std::db` + `std::nuf` handlers in `examples/api/handlers/*`; test fixture writes/reads SQLite | `a_database_backed_nxl_api_over_real_http` (also verifies rows via NDB from Rust) |
| OpenAPI description | `web.rs` ~656 `format!("NXL handler {}", route.handler)` | `the_openapi_description_marks_the_handler_route` |
| Documentation / examples | `docs/20-web-applications.md` §Handler routes; `examples/api/{README.md,nxl.toml,handlers/*.nxl}` | inspected, not executed |

All **19** tests in `compiler/tests/phase_2_handler_tests.rs` were read and mapped. The test harness drives real sockets (`127.0.0.1:0`) through `web::build_app(...).into_router()`.

## 4. Classification

### Implemented and tested (coverage inspected; execution blocked in this environment)

- Route registration, request-map delivery, and JSON response with status/header — tests 1–3.
- Error containment: exceptions, faults, missing file, missing function, non-map return, invalid status, unknown key, compile failure — tests 4–11.
- Handler-owned input validation — test 12.
- Manifest rejection of conflicting/unsafe declarations — tests 13–16.
- Database-backed NXL API over real HTTP, with SQLite row verification — test 17.
- OpenAPI marking and degraded-server binding — tests 18–19.

Qualification: these classifications are based on reading the test source and implementation; **none of the 19 tests was executed here** (§2).

### Implemented but incompletely tested

This does **not** mean defective. Each row states the implementation path, the missing coverage and the classification.

| Item | Implementation path | Missing coverage | Classification |
|---|---|---|---|
| Concurrent handler execution / compile cache | `handler.rs::cached_handler` (Mutex-protected HashMap); fresh VM per request in `respond` | No test issues concurrent requests to the same handler; cache locking and per-request isolation not independently verified | Implemented; not independently verified |
| Handler-supplied header safety | `response_from_value` validates via `HeaderName`/`HeaderValue` | No test with CR/LF or invalid header name/value from an NXL handler | Implemented enforcement; untested risk |
| Request body size | `handler.rs::respond` receives `axum::body::Bytes`; no handler-specific cap | No oversized-body test; no evidence of a large-request refusal | Untested risk; no demonstrated vulnerability |
| DB error inside a handler | `std::db` errors are catchable as `NXL11019` (Phase 1.5) | No Phase 2 test asserting a DB failure yields a safe response | Implemented elsewhere; untested in Phase 2 |
| Unknown route / method mismatch | axum router (`web.rs` ~671–748) | Not asserted in the Phase 2 suite for handler-configured sites | Untested risk |
| Default content type | `response_from_value` adds `text/plain; charset=utf-8` when absent | No assertion of the default on a plain-body handler response | Implemented; untested detail |
| Secure headers on handler responses | middleware in `nuf::into_router` (`cors_headers`) | Phase 2 suite does not assert nosniff / referrer-policy / x-frame-options on handler routes | Implemented; untested in this suite |
| Handler path validation | lexical checks in `web.rs` 278–298 (`..`, absolute, `.nxl`) | No symlink/canonicalisation test | Implemented lexical enforcement; untested risk |
| Backend parity | handlers execute only through `vm::execute_handler` | No JS/Rust-backend handler path or test stating the VM-only boundary | Implemented VM-only; undocumented in tests |
| Cache growth | `SiteContext::handler_programs` HashMap, no eviction | No bounding/eviction test | Implemented; no bound |
| rustfmt cleanliness | `cargo fmt --all -- --check` | Fails on five Phase 2 files (§5) | **Demonstrated defect** (not merely untested) |

### Environment-blocked

- `cargo clippy --all-targets -- -D warnings` — could not complete; build fails in `windows-sys` (missing assembler for dlltool). No lint finding was observed, and none is claimed.
- `cargo test --workspace --no-fail-fast` — could not complete; same build failure. 0 tests executed.
- Therefore the CI quality gate cannot be called green, and no test pass count for this run exists.

### Not implemented

- Execution timeout / cancellation / resource limits for handlers (`handler.rs::respond` uses `spawn_blocking` with no timeout).
- Handler-cache bounding or eviction.
- A JavaScript or Rust-backend execution path for NXL handlers.
- A formal owner acceptance artefact for Phase 2.

### Formally accepted

**NOT ACCEPTED.** A repository-wide search of `*.md` found no Phase 2 approval or acceptance artefact. Passing tests (even if observed) would not constitute acceptance.

## 5. Defects found (recorded, not fixed)

**PR-5 — Phase 2 source is not rustfmt-clean.** `cargo fmt --all -- --check` exit 1 with diffs in:

- `compiler/src/handler.rs` lines 124, 189, 251
- `compiler/src/lib.rs` line 8 (module ordering `handler`/`hir`)
- `compiler/src/vm.rs` line 3823
- `compiler/src/web.rs` lines 534, 675
- `compiler/tests/phase_2_handler_tests.rs` lines 105, 368, 394, 510

No source file was modified by this closeout.

## 6. Documentation synchronisation

`PRODUCTION_READINESS.md` was updated only to: (a) replace the stale "NXL-authored routes are not implemented" gap on the NUF row with the Phase 2 reality and its limits; (b) remove the resolved "NXL-authored server routes" item from the verdict while retaining genuinely outstanding blockers; (c) register PR-5 and the environment-blocked verification snapshot; (d) add a pointer to the current evidence date. No other section was removed or rewritten.

## 7. Authorisation compliance

| Constraint | Compliance |
|---|---|
| Source and tests read-only | Yes — no source/test file modified |
| Only two documents written | Yes — this report and `PRODUCTION_READINESS.md` |
| Git operations prohibited | Yes — only read-only `git rev-parse`, `git log`, `git status` used |
| New implementation prohibited | Yes |
| Release declaration prohibited | Yes — no tag, no 1.0 / production-ready claim |
| Baseline mismatch → stop | Baseline matched; no stop required |

**Final position:** Phase 2 is implemented in code and covered by 19 inspected tests, but its verification gates are environment-blocked here, it has a demonstrated formatting defect (PR-5), several incompletely tested behaviours, and no formal acceptance. Phase 1 and Phase 2 commits are preserved unchanged.
