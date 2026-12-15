# Programme B Phase 4R — P4R.2 NUF/HTTP Runtime Hardening Report

**Status:** P4R.2 COMPLETE — PENDING OWNER REVIEW  
**Programme:** NEXORA Programme B Phase 4R  
**Work package:** P4R.2 — NUF/HTTP runtime hardening  
**Date:** 2026-12-06  
**Repository:** `C:\xampp\htdocs\nxl`  
**GitHub:** `https://github.com/NEXORA-Ecosystem/NEXORA`  
**HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c`  
**Branch:** `main`  
**Authorisation:** Owner selected **Remediate** for the five Phase 2 security risks and then gave explicit approval to proceed after P4R.1 ("Approved - proceed"). This report records P4R.2 execution only.

> This report is a P4R.2 implementation/verification artefact only. It does not declare production readiness, accept Phase 3, close the Phase 2 risk register, authorise P4R.3, or certify any release.

---

## 1. Scope

P4R.2 addressed NUF/HTTP runtime hardening items from the Phase 4 audit and the P4R.0 dependency map:

| Audit item | P4R.2 handling |
|---|---|
| P4.2-G1 GET/POST-only routing; no native PUT/PATCH/DELETE | **Documented limitation retained.** No method expansion implemented. Added/confirmed regression evidence for 405 behavior on wrong method for routed paths. |
| P4.2-G2 handler timeout/cancellation/resource cap | **Partially remediated in P4R.1; verified/documented in P4R.2.** 30-second HTTP-layer deadline returns generic 504. No cooperative VM cancellation implemented. |
| P4.2-G3 unbounded handler cache | **Remediated in P4R.1; verified in P4R.2.** Bounded LRU cache (capacity 128) covered by unit test. |
| P4.2-G4 handler path validation lexical / no canonicalization proof | **Remediated in P4R.1; strengthened by P4R.2 test.** Canonicalized containment check exists; added symlink-escape regression test (OS-skip only when symlink creation is not permitted). |
| P4.2-G5 no independent Phase 4 HTTP conformance sweep | **Partially addressed.** Added targeted method/route conformance regressions to existing suites; no claim of a full external HTTP conformance sweep. |

No new HTTP methods, no new routing features, no public API break, and no CI/workflow change were made.

---

## 2. Changes made

### 2.1 Runtime/behaviour changes

No new runtime behaviour changes were introduced in P4R.2 beyond the already-applied P4R.1 security remediations. P4R.2 added regression coverage and documentation alignment for the hardened behaviour.

P4R.1 runtime changes that P4R.2 verified/documented:
- `compiler/src/web.rs`: bounded `HandlerCache` LRU (capacity 128) and `SiteContext::resolve_handler_path` lexical + canonicalized containment.
- `compiler/src/handler.rs`: redacted internal diagnostics (`security::redact_diagnostic`), generic 500 client response, 30s `HANDLER_TIMEOUT` via `tokio::time::timeout` around `spawn_blocking`, generic 504 on timeout.

### 2.2 Tests added

| File | Test | Purpose |
|---|---|---|
| `compiler/tests/web_tests.rs` | `a_wrong_method_on_a_routed_page_path_is_method_not_allowed` | Confirms wrong method on existing GET page route returns 405. |
| `compiler/tests/web_tests.rs` | `a_wrong_method_on_a_post_only_route_is_method_not_allowed` | Confirms GET on POST-only page route returns 405. |
| `compiler/tests/phase_2_handler_tests.rs` | `a_wrong_method_on_a_handler_route_is_method_not_allowed` | Confirms wrong method on NXL handler route returns 405. |
| `compiler/src/web.rs` (unit) | `handler_context_rejects_symlink_escape_when_link_can_be_created` | Confirms symlinked handler path resolving outside project root is rejected when symlink creation is available. If OS policy blocks symlink creation, the test returns without failing. |

Existing P4R.1/P4R.2-related tests also remained green:
- `web::handler_cache_tests::handler_cache_evicts_least_recently_used_entries`
- `web::handler_context_tests::handler_context_resolves_relative_paths_inside_the_project`
- `phase_2_handler_tests` handler escape/invalid response/internal-error cases
- `web_tests` static path traversal and unrouted-path behavior

### 2.3 Documentation updated

| File | Update |
|---|---|
| `docs/07-nuf.md` | Documented 30s handler deadline / generic 504 timeout response, bounded handler LRU cache, GET/POST-only route methods and router default 405 behavior for wrong method on routed paths. Noted timeout does not cooperatively cancel blocking VM work. |
| `docs/20-web-applications.md` | Documented GET/POST-only manifest methods and 30s handler deadline / generic 504 behavior. |

No README/PRODUCTION_READINESS/CI/release docs were changed.

---

## 3. Verification

### 3.1 Commands and exits

All Rust commands were run from `C:\xampp\htdocs\nxl\compiler` with MSVC toolchain (`+stable-x86_64-pc-windows-msvc`).

| Command | Exit | Evidence |
|---|---:|---|
| `cargo +stable-x86_64-pc-windows-msvc fmt --all` | 0 | command output (no diff) |
| `cargo +stable-x86_64-pc-windows-msvc test --test web_tests a_wrong_method_on_a_routed_page_path_is_method_not_allowed -- --nocapture --test-threads=1` | 0 | passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test phase_2_handler_tests a_wrong_method_on_a_handler_route_is_method_not_allowed -- --nocapture --test-threads=1` | 0 | passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --test-threads=1` | 0 | 32 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --test phase_2_handler_tests -- --test-threads=1` | 0 | 20 passed |
| `cargo +stable-x86_64-pc-windows-msvc test --lib handler_context_rejects_symlink_escape_when_link_can_be_created -- --nocapture --test-threads=1` | 0 | passed |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r2b_fmt.log` |
| `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r2b_clippy.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r2c_full_workspace.log` |

### 3.2 Results

| Suite | Result |
|---|---:|
| Targeted new web method test | 1 passed, 0 failed |
| Targeted new handler method test | 1 passed, 0 failed |
| Targeted symlink containment unit test | 1 passed, 0 failed |
| `web_tests` | 32 passed, 0 failed |
| `phase_2_handler_tests` | 20 passed, 0 failed |
| Full workspace | 52 result blocks, **1327 passed**, 0 failed, 0 ignored, 0 filtered |

### 3.3 Exact Clippy result

The exact CI-equivalent Clippy gate after the final P4R.2 edits produced:

```text
Finished `dev` profile [unoptimized + debuginfo] target(s)
Exit code: 0
```

No Clippy warnings/errors remained (`-D warnings`).

---

## 4. Residual risks / limitations (not closed)

| Item | Status | Notes |
|---|---|---|
| P4.2-G1 GET/POST-only routing | Open limitation | No PUT/PATCH/DELETE/native method expansion implemented. Manifest still rejects unsupported methods. |
| P4.2-G2 timeout/cancellation | Partially mitigated / residual | 30s deadline and generic 504 exist, but blocking VM work is not cooperatively cancelled and may continue in background after timeout. |
| P4.2-G3 cache bounds/eviction | Mitigated / residual design limit | Bounded LRU 128 exists; no configurable size/TTL/metrics. |
| P4.2-G4 handler path escape | Mitigated with evidence gap boundary | Lexical + canonical containment implemented; symlink test passes when symlink creation is permitted, otherwise skips by OS policy. No claim of universal OS-level symlink proof beyond that guarded test + canonicalization check. |
| P4.2-G5 independent HTTP conformance sweep | Partially addressed | Targeted regressions added; no full external HTTP conformance sweep performed. |
| P4.5-R5 JS/Rust backend parity | Open / previously documented | P4R.1 added parity rejection regression for VM-only `std::db` capability; full native handler parity not implemented. |

No Phase 2 risk is declared closed by this report.

---

## 5. Files changed for P4R.2

P4R.2-specific source/test/doc changes in this package:

- `compiler/src/web.rs` (symlink-escape containment unit test; also contains P4R.1 cache/path containment code)
- `compiler/tests/web_tests.rs` (wrong-method route conformance tests)
- `compiler/tests/phase_2_handler_tests.rs` (wrong-method handler route conformance test)
- `docs/07-nuf.md` (runtime limit/method behavior documentation)
- `docs/20-web-applications.md` (runtime limit/method behavior documentation)

P4R.1 files already changed earlier in this worktree and preserved (not reverted): `compiler/src/handler.rs`, `compiler/src/security.rs`, `compiler/tests/security_tests.rs`, `compiler/tests/language_frontend_tests.rs`, and P4R.1 report.

No `.github/workflows/ci.yml`, no Cargo manifest, no release scripts, and no unrelated refactors.

---

## 6. Integrity

| Item | Value |
|---|---|
| HEAD | `2203d916c4874e8bda020d1e089ee4cbc3a9493c` |
| Branch | `main` |
| Staged changes | none |
| Git mutations | none |
| Working tree | dirty/uncommitted (pre-existing + P4R.1/P4R.2 work preserved) |
| Status at report time | 60 lines: 37 modified, 23 untracked, 0 staged |

This P4R.2 report is an additional untracked evidence artefact.

---

## 7. Stop gate

P4R.2 is complete and pending owner review.

**Do not begin P4R.3 or any later Phase 4R work package without separate explicit written owner authorisation.** No production readiness, release readiness, or phase-closure declaration is made.

