# Programme B Phase 4R — P4R.1 Security Remediation and Verification Report

**Status:** P4R.1 COMPLETE — PENDING OWNER REVIEW  
**Programme:** NEXORA Programme B Phase 4R  
**Work package:** P4R.1 — Security risk remediation  
**Date:** 2026-12-06  
**Repository:** `C:\xampp\htdocs\nxl`  
**GitHub:** `https://github.com/NEXORA-Ecosystem/NEXORA`  
**HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c`  
**Branch:** `main`  
**Authorisation:** Owner authorisation dated 2026-12-06, approving P4R.0 only; the owner then selected **Remediate** for all five Phase 2 security risks before P4R.1 execution.

> This report is a P4R.1 implementation and verification artefact only. It does not declare production readiness, accept Phase 3, close the Phase 2 risk register, authorise Phase 4R.2, or certify any release.

---

## 1. Scope and owner decisions

P4R.1 was authorised to remediate the five Phase 2 security risks recorded by the Phase 4 audit and later selected for remediation by the owner:

1. Database error handling in handlers.
2. Handler path escape.
3. Unbounded handler cache.
4. Handler timeout/cancellation.
5. JS/Rust backend parity.

The owner decisions supplied immediately before P4R.1 implementation were:

| Risk | Owner disposition |
|---|---|
| DB errors inside handlers | Remediate |
| Handler path escape | Remediate |
| Unbounded handler cache | Remediate |
| Handler timeout/cancellation | Remediate |
| JS/Rust backend parity | Remediate |

No risk disposition was selected by the agent.

---

## 2. Implementation performed

### 2.1 Database error handling

- Added `security::redact_diagnostic` in `compiler/src/security.rs`.
- Updated `nxl handler::internal_error` to accept the failure cause, redact it with the new database-aware redaction helper, log the redacted text, and return the existing generic client-safe `500 Internal Server Error`.
- The client response remains deliberately generic and does not expose driver, SQL, credential or handler detail.
- Added regression test `security_tests::redact_diagnostic_hides_sql_and_secrets`.

### 2.2 Handler path containment

- Added `SiteContext::resolve_handler_path` in `compiler/src/web.rs`.
- The method rejects absolute paths and `..` segments, canonicalises the project root and candidate handler path, and requires the resolved path to remain under the project root.
- Updated `nxl handler::cached_handler` to call this containment check before compiling/loading a handler.
- Added unit tests for an in-root relative handler and for a `..` escaping handler.

### 2.3 Unbounded handler cache

- Replaced the unbounded mutex-protected `HashMap` handler cache with a bounded LRU cache (`HandlerCache`) in `compiler/src/web.rs.
- The initial cache capacity is 128 entries.
- Hits refresh LRU recency; inserts evict least-recently-used entries.
- Added unit regression test for LRU eviction.

### 2.4 Handler timeout/cancellation

- Added `HANDLER_TIMEOUT` of 30 seconds in `compiler/src/handler.rs`.
- Wrapped the blocking handler execution future in `tokio::time::timeout`.
- On timeout, the handler returns a client-safe generic `504 Gateway Timeout` response.

### 2.5 JS/Rust backend parity

- Added regression coverage confirming that VM-only backend capabilities are handled consistently: for `std::db`, the VM target accepts the capability while the JavaScript and Rust backends reject it with diagnostic code `NXL2007`.

---

## 3. Files changed by P4R.1

The source and test changes in this work package were confined to:

| File | Change |
|---|---|
| `compiler/src/web.rs` | Bounded handler LRU, handler-path containment, unit tests. |
| `compiler/src/handler.rs` | Redacted internal error handling, handler timeout, bounded-cache integration. |
| `compiler/src/security.rs` | Added `redact_diagnostic`. |
| `compiler/tests/security_tests.rs` | Added database diagnostic redaction test. |
| `compiler/tests/language_frontend_tests.rs` | Added backend parity regression test. |

No change was made to:

- `.github/workflows/ci.yml`,
- `compiler/Cargo.toml`,
- CI scripts,
- release scripts,
- implementation outside the security remediation scope,
- documentation beyond source/test edits required by the work package.

---

## 4. Verification evidence

### 4.1 Commands, exits and evidence

All Rust commands were run from `C:\xampp\htdocs\nxl\compiler` using the MSVC-equivalent toolchain selected for this programme.

| Gate | Command | Exit | Evidence log |
|---|---|---:|---:|---|
| Formatting | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r1_fmt.log` |
| Exact Clippy CI gate | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r1_clippy.log` |
| Full workspace tests | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r1_full_workspace.log` |
| Targeted handler tests | `cargo +stable-x86_64-pc-windows-msvc test --test phase_2_handler_tests -- --test-threads=1` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r1_phase2_handler_tests.log` |
| Targeted web tests | `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --test-threads=1` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r1_web_tests.log` |
| Targeted security tests | `cargo +stable-x86_64-pc-windows-msvc test --test security_tests -- --test-threads=1` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r1_security_tests.log` |
| Targeted handler/cache/path unit tests | `cargo +stable-x86_64-pc-windows-msvc test --lib handler -- --test-threads=1` | 0 | Run through lib test target |
| Targeted backend-parity test | `cargo +stable-x86_64-pc-windows-msvc test --test language_frontend_tests js_and_rust_backends_agree_that_vm_only_backend_capabilities_are_unsupported -- --test-threads=1` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r1_language_frontend_tests.log` |
| Rust compile check | `cargo +stable-x86_64-pc-windows-msvc check --all-targets` | 0 | Completed after final source edits |

Note: targeted logs were written to the phase 4/phase 5 temporary log namespace where applicable; the final P4R.1 runs used the `p4r1_*` prefixes shown above where captured.

### 4.2 Test counts

| Suite | Result |
|---|---:|
| Full workspace | 52 result blocks, **1,323 passed**, **0 failed**, 0 ignored, 0 filtered |
| Phase 2 handler tests | **19 passed**, 0 failed |
| Web tests | **30 passed**, 0 failed |
| Security tests | **12 passed**, 0 failed |
| Handler cache/path unit tests | **2 passed**, 0 failed |
| Backend-parity regression test | **1 passed**, 0 failed |

### 4.3 Exact Clippy result

The exact CI Clippy gate after the final P4R.1 source edits produced:

```text
COUNT= 0
```

and exited `0`. No Clippy findings remained.

---

## 5. Behavioural and residual findings

### 5.1 Implemented remediation

- DB errors are redacted before server-side logging and remain absent from generic client responses.
- Handler paths are checked against the project root after lexical validation and canonicalisation.
- Handler compilation cache is bounded at 128 entries with LRU eviction.
- Handler execution is bounded by a 30-second HTTP-layer timeout and returns a generic `504`.
- Backend unsupported-capability handling is regression-tested for JS/Rust parity.

### 5.2 Residual limitations

- The HTTP-layer timeout uses `tokio::time::timeout` around `spawn_blocking`; it bounds waiting but does not fully implement cooperative cancellation deep inside the synchronous VM execution path.
- Full native handler execution parity was not implemented in P4R.1; the added parity test establishes consistent rejection of VM-only capability use in the JS and Rust backends.
- The timeout response is generic and client-safe, but the exact timeout semantics remain a design point for a later authorised package.

---

## 6. Integrity and stop gate

Before and after P4R.1 implementation:

| Item | Result |
|---|---|
| HEAD | `2203d916c4874e8bda020d1e089ee4cbc3a9493c` |
| Branch | `main` |
| Staged changes | None |
| Git mutations | None |
| Source/test changes during final P4R.1 verification | None after the authorised P4R.1 edits |
| CI workflow modified | No |
| Clippy bypass introduced | No |

Current status after P4R.1 source edits and creation of this report was recorded as:

| Metric | Value |
|---|---:|
| Modified tracked files | 34 |
| Untracked entries | 22 |
| Staged changes | 0 |
| Total short status lines | 56 |

No Git operation was performed.

---

## 7. Conclusion and stop gate

P4R.1 completed the authorised security remediation work package:

- Database error handling and redaction strengthened.
- Handler path containment strengthened.
- Handler cache bounded with LRU eviction.
- Handler timeout added with generic client-safe response.
- Backend parity regression coverage added.

Verification completed with:

- Formatting: exit 0.
- Exact Clippy gate: exit 0, zero findings.
- Full workspace tests: exit 0, 52 blocks, 1,323 passed, 0 failed.
- Targeted handler/web/security/cache/path/backend-parity tests: all passed.

**Stop gate:** P4R.1 is complete and pending owner review. Do not begin P4R.2 or any subsequent work package without separate explicit written owner authorisation. No release readiness or production readiness declaration has been made.