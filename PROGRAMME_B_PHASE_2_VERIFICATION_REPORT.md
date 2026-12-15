# Programme B — Phase 2 Verification Report

**Task:** Phase 2 verification remediation (verification and documentation only)
**Date:** 2026-11-27
**Repository:** `C:\xampp\htdocs\nxl`
**Acceptance status:** ACCEPTED WITH DOCUMENTED EXCEPTIONS by explicit owner decision recorded in `PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md`. Passing gates alone did not constitute acceptance.

---

## 1. Baseline

| Check | Result |
|---|---|
| HEAD | `2203d916c4874e8bda020d1e089ee4cbc3a9493c` |
| Parent | `2a7f65b29dc0e3367a7bbe107beebea0997a25e8` |
| Working tree | Only the authorised closeout/verification documents are modified or untracked; no source or test file changed |
| Commits | No commit, tag, push or other Git mutation was performed |

## 2. Host remediation (objective 1)

The previous host could not compile: the installed GNU toolchain's `dlltool.exe` created a **0-byte** import library and failed with `CreateProcess` because no assembler (`as.exe`) exists on the machine.

Resolution, without any repository change:

- Confirmed `link.exe` (MSVC) and the Windows SDK were already installed.
- Installed/confirmed `stable-x86_64-pc-windows-msvc` via `rustup toolchain install ... --profile minimal --component clippy,rustfmt` (exit 0; rustc/cargo 1.100.0).
- Ran all Rust gates under `vcvars64.bat` with the MSVC-host toolchain (`cargo +stable-x86_64-pc-windows-msvc ...`), which builds host dependencies without `dlltool`.
- A diagnostic `test.dll` artefact created in the repository root by the earlier dlltool experiment was removed; the tree now contains only the authorised documents.

Python 3.15.2 and Node 26.13.1 were already available.

## 3. Observed verification results

All cargo commands were run from `C:\xampp\htdocs\nxl\compiler` under `vcvars64.bat` with `C:\Users\mirro\.cargo\bin` on `PATH`. Exact output and exit code were captured; individual test results come from test-runner output, never from a suite exit code.

| Objective | Command | Exit | Observed result |
|---|---|---|---|
| 2 — formatting | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | **1** | FAIL — 11 rustfmt diff sites (PR-5, unchanged; no source edit made) |
| 3 — Phase 2 tests | `cargo +stable-x86_64-pc-windows-msvc test --test phase_2_handler_tests` | **0** | **19 passed, 0 failed, 0 ignored, 0 measured, 0 filtered** (30.07 s) |
| 4 — full suite | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` | **0** | **51 result lines: 1,314 passed, 0 failed, 0 ignored, 0 filtered**; doc-tests 0 |
| 5 — CI Clippy gate | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | **101** | FAIL — 296 lint errors in `nxl-compiler` (lib and lib test) |

### 3.1 Formatting (PR-5 — still open)

`cargo fmt --all -- --check` reports diffs at:

- `src/handler.rs` 124, 189, 251
- `src/lib.rs` 8
- `src/vm.rs` 3823
- `src/web.rs` 534, 675
- `tests/phase_2_handler_tests.rs` 105, 368, 394, 510

PR-5 remains **open by owner decision**; this task was explicitly prohibited from changing source or test files.

### 3.2 Clippy gate

296 errors under `-D warnings`. Lint distribution:

| Lint | Count |
|---|---|
| `result_large_err` | 280 |
| `too_many_arguments` | 3 |
| `needless_borrow` | 2 |
| `manual_is_multiple_of` | 2 |
| `collapsible_if`, `needless_lifetimes`, `mem_replace_with_default`, `needless_bool`, `format_in_format_args`, `manual_div_ceil`, `unnecessary_unwrap`, `derivable_impls`, `unnecessary_sort_by` | 1 each |

File distribution (top): `src/nir.rs` 59, `src/parser.rs` 56, `src/cli.rs` 54, `src/wasm_backend.rs` 36, `src/mobile.rs` 23, `src/backend.rs` 19, `src/project.rs` 11, `src/vm.rs` 11, plus smaller counts elsewhere.

**Two findings were in Phase 2 code:** `src/handler.rs:232:47` — the `spawn_blocking` closure returned a 144-byte `Diagnostic` error — and `src\vm.rs:3823:6` — `execute_handler` returned the same large `Diagnostic` error. This is recorded honestly; neither was fixed during this verification-only task. The CI gate is therefore **red** and must not be described as green.

### 3.3 Phase 2 tests (19/19)

Every test in `compiler/tests/phase_2_handler_tests.rs` passed:

`a_handler_route_answers_a_real_http_request`, `route_parameter_query_header_and_cookie_reach_the_handler`, `a_json_body_reaches_the_handler`, `an_exception_inside_the_handler_returns_a_bare_500`, `a_handler_fault_never_leaks_its_message`, `a_non_map_return_returns_a_bare_500`, `an_out_of_range_status_returns_a_bare_500`, `an_unknown_response_key_returns_a_bare_500`, `a_handler_that_does_not_compile_returns_a_bare_500`, `a_missing_handler_file_returns_a_bare_500`, `a_handler_without_the_handler_function_returns_a_bare_500`, `the_handler_can_answer_with_its_own_status_and_error_body`, `a_route_with_both_page_and_handler_is_rejected`, `a_handler_path_that_escapes_the_project_is_rejected`, `a_handler_that_is_not_nxl_is_rejected`, `validate_on_a_handler_route_is_rejected`, `a_database_backed_nxl_api_over_real_http`, `the_openapi_description_marks_the_handler_route`, `the_server_binds_and_serves_other_routes_when_a_handler_cannot_compile`.

### 3.4 Full workspace suite

51 result lines, 1,314 passed, 0 failed, 0 ignored, 0 filtered, doc-tests 0. The `ffi_tests` target now passes (Python is installed), so the historical environmental blocker no longer applies. All Phase 1 and A-series/B1 suites remain green.

## 4. Objective 6 — targeted integration/security probes

Dedicated tests for the identified gaps do not exist, and authorisation prohibited adding test files. Instead, manual HTTP probes were executed against the real `nxlc serve` binary using a temporary project **outside the repository** (`C:\Users\mirro\AppData\Local\Temp\opencode\p2probe`). No probe files were added to the repository; the server process was terminated after each run.

| Gap probed | Probe | Observed result | Classification |
|---|---|---|---|
| Default content type | `GET /plain`, handler returns `std.nuf.response(200, "hello")` | 200, body `hello`, `content-type: text/plain; charset=utf-8` | Verified |
| Secure headers on handler responses | same response headers | `x-content-type-options: nosniff`, `referrer-policy: strict-origin-when-cross-origin`, `x-frame-options: DENY` present | Verified |
| Unknown route | `GET /does-not-exist` | 404, real 404 page, secure headers present | Verified |
| Method mismatch | `GET /post` (POST-only route) | 405 with `allow: POST` | Verified |
| Handler-supplied header safety | handler calls `with_header(r, "X-Evil", "a\nb: c")` | bare 500, body `Internal Server Error`; stderr: `header 'X-Evil' has an invalid value`; no injected header reached the client | Verified safe; no vulnerability demonstrated |
| Concurrent requests / cache | 20 parallel `GET /plain` | all 20 returned 200; no errors | Partially verified (small concurrent sample, not a stress test) |
| Request body size | `POST /post` with 1 MiB body | 204 accepted | Observed; no handler-specific size cap demonstrated (risk, not vulnerability) |
| DB error inside handler | not probed | — | Remains incompletely tested in Phase 2 (`std::db` error behaviour is covered by Phase 1.5 tests) |
| Symlink-style handler path escape | not probed | lexical validation in `web.rs` 278–298; no canonicalisation test | Remains untested risk |
| Cache bounding / eviction | not probed | `SiteContext::handler_programs` is an unbounded HashMap | Not implemented / untested |
| Handler execution timeout | not probed | `handler.rs::respond` uses `spawn_blocking` with no timeout or cancellation | Not implemented / untested |
| JS/Rust backend parity | not probed | handlers execute only via `vm::execute_handler` | VM-only by design; no backend path to test |

**Security rule applied:** an untested risk is not reported as a vulnerability. The only demonstrated security-relevant behaviour here is the correct refusal of an invalid handler-supplied header value.

## 5. Status after initial verification (pre-remediation)

| Area | Status |
|---|---|
| Phase 2 implementation | Implemented; 19/19 tests executed and passed |
| Full workspace tests | Green: 1,314 passed, 0 failed |
| Formatting gate | Red (PR-5, open by owner decision) |
| Clippy `-D warnings` gate | Red (296 errors; includes two Phase 2 findings) |
| Gap coverage | Targeted probes executed; several risks remain untested |
| Formal acceptance | **ACCEPTED WITH DOCUMENTED EXCEPTIONS** — owner decision artefact recorded; passing tests alone did not change this |
| Release declaration | None; no tag cut, no 1.0 / production-ready claim |

## 6. Authorisation compliance

| Constraint | Compliance |
|---|---|
| No source-code or test-file changes | Yes |
| PR-5 kept separate | Yes — recorded, not fixed |
| No git operations beyond read-only inspection | Yes |
| No release declaration | Yes |
| Acceptance remains owner decision | Yes |
| Two deliverables only | This report plus the minimal readiness-snapshot update |

**End state:** verification is complete and evidence-backed. PR-5 formatting remediation and Phase 2 formal acceptance each require a separate owner decision.

---

## 7. Post-remediation verification closure (2026-11-28)

The pre-remediation results above are preserved as the verification snapshot. After explicit owner authorisation, the narrowly scoped quality-remediation task applied PR-5 formatting and fixed both Phase 2 Clippy findings. Full evidence is in `PROGRAMME_B_PHASE_2_QUALITY_REMEDIATION_REPORT.md`.

| Gate | Command | Exit | Result |
|---|---|---|---|
| Formatting | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | **0** | PASS — no rustfmt diffs |
| Phase 2 tests | `cargo +stable-x86_64-pc-windows-msvc test --test phase_2_handler_tests` | **0** | PASS — 19 passed, 0 failed, 0 ignored, 0 filtered |
| Full workspace | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | **0** | PASS — 51 result lines: **1,314 passed, 0 failed, 0 ignored, 0 filtered**; doc-tests 0 |
| CI Clippy gate | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | **101** | FAIL — 294 pre-existing errors; no Phase 2 finding remains |

The full suite was run with serialized test threads because `p6_rust_tests` stalls when two of its tests spawn `rustc` concurrently on this host; that target passed 6/6 in 73.24 s in isolation. An interrupted build also left one corrupt `.pdb`, which was removed before the final run. Neither issue is a source regression, and no test was skipped.

After remediation, formatting and functional/regression gates are green. The CI Clippy gate remains red on the unrelated backlog. Formal Phase 2 acceptance was subsequently recorded as **APPROVED WITH DOCUMENTED EXCEPTIONS**; no release tag or 1.0 readiness claim was made.

## 8. Independent Clippy baseline comparison (2026-11-28)

After owner request, the pre-Phase-2 parent `2a7f65b29dc0e3367a7bbe107beebea0997a25e8` was extracted to a temporary directory and the identical Clippy gate was run there without modifying the repository. The parent gate exited **101** with **294** findings; the post-remediation gate also exited **101** with **294** findings. The by-file and by-lint distributions are identical, and zero file/lint findings are unique to the current tree. Full commands, hashes, and tables are in `PROGRAMME_B_PHASE_2_CLIPPY_BASELINE_COMPARISON_REPORT.md`.

This independently confirms the pre-existing classification. The owner subsequently accepted that backlog as a documented non-blocking Phase 2 exception. This does not declare CI green, certify production readiness, or authorise Phase 3.
