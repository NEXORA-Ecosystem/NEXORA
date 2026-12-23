# Programme C Security and Risk Register

**Programme:** NEXORA Programme C | **Baseline:** `fe5bfd1` | **CI:** run `51188526469` green
**Mode:** assessment only - no risk below is claimed fixed. Task IDs refer to `PROGRAMME_C_IMPLEMENTATION_ROADMAP.md`.

---

## 1. Purpose and scope

This register consolidates security and reliability risks for the NEXORA language, runtime, web framework, database layer, toolchain, ecosystem and release process at baseline `fe5bfd1`. It re-verifies the previously identified NUF/runtime risks against current source (per the assignment) and records newly identified risks from this assessment.

## 2. Method and severity scale

Each risk is classified by evidence:

- **Verified addressed** - source or test evidence shows the issue is closed.
- **Open** - evidence shows the issue persists.
- **Partial** - some mitigation exists but the risk is not closed.
- **Unknown** - not verified in this pass.

Severity: **Critical** (exploitable by an anonymous remote user or breaks core correctness), **High** (serious security/reliability impact), **Medium** (needs preconditions or affects robustness), **Low** (hardening/documentation).

Likelihood: High / Medium / Low, from current evidence.

## 3. Summary

| Status | Count |
|---|---|
| Verified addressed | 2 (R-01, R-02) |
| Partial | 5 (R-03, R-04, R-05, R-14, R-17) |
| Open | 15 (R-06..R-13, R-15, R-16, R-18..R-23) |
| Unknown | 4 (R-24..R-27) |
| Environment-blocked | 2 (R-28, R-29) |

## 4. Risk register

### 4.1 Runtime and web server

| ID | Risk | Evidence | Severity | Likelihood | Status | Treatment (task) |
|---|---|---|---|---|---|---|
| R-01 | Handler path traversal / symlink escape | `web.rs:605-618` canonicalizes and confines to root; regression test `web.rs:1014` | High | Low | **Verified addressed** (residual: symlink test is conditional) | Keep; add adversarial test in C2-04 |
| R-02 | Unbounded handler program cache | Bounded LRU capacity 128 (`web.rs:563-599`) | Medium | Low | **Verified addressed** | Monitor cache metrics in C2-06 |
| R-03 | Handler timeout does not stop execution | `tokio::time::timeout` around `spawn_blocking` (`handler.rs:241-251`); the blocking task cannot be cancelled | Medium | Medium | **Partial** | C1-06 |
| R-04 | No explicit HTTP request body limit | No `DefaultBodyLimit` anywhere in `compiler/src` (grep) | High | Medium | **Open** | C1-05 |
| R-05 | VM/JS/WASM/native parity not enforced | Manual parity tests only; documented refusals in each backend | Medium | Medium | **Partial** | C1-08 |
| R-06 | Weak session token generation | `DefaultHasher` over (pid, nanos) (`nuf.rs:299-311`); not a CSPRNG | **Critical** | Medium | **Open** | C1-01 |
| R-07 | Unbounded, non-expiring sessions | `Mutex<HashMap>` with no TTL/eviction (`nuf.rs:289-341`) | High | High | **Open** | C1-02 |
| R-08 | In-memory-only users/sessions | `AuthStore`/`SessionStore` process memory (`nuf.rs:289-431`); all state lost on restart | High | High | **Open** | C2-02 |
| R-09 | Security primitives not enforced | `ssrf_check`, `safe_join`, `Capabilities` have no call sites outside `security.rs` | High | Medium | **Open** | C1-03, C1-04 |
| R-10 | `std::http` SSRF exposure | No `ssrf_check` call in `stdlib.rs`; arbitrary hosts reachable | High | Medium | **Open** | C1-03 |
| R-11 | `std::fs` not path-confined | No `safe_join` call in `stdlib.rs` | Medium | Medium | **Open** | C1-03 |
| R-12 | No TLS for HTTP client | `https://` rejected (`stdlib.rs:1569-1573`) | Medium | High | **Open** | C1-07 |
| R-13 | NUF implements GET/POST only while claiming verbs | `web.rs:755-817`, `nuf.rs:709-718`; no put/patch/delete in src | Medium | High | **Open** | C2-01 |
| R-14 | No rate limiting on the server | `security::RateLimiter` exists but is unwired | Medium | Medium | **Partial** (primitive exists) | C2-03 |
| R-15 | WebSocket auth/backpressure absent | Upgrade handlers accept without auth (`nuf.rs:952-969`) | Medium | Medium | **Open** | C2-06 |
| R-16 | No request timeout for non-handler routes | No `TimeoutLayer` in src | Medium | Medium | **Open** | C1-05 |
| R-17 | NLS intermittent empty stdio responses | Observed once (CR.4), never reproduced (7+ runs); no root cause | Low | Low | **Partial** (unresolved) | C7-06 |
| R-18 | Other tests may share the CR.9 temp-race pattern | e.g. `phase_2_handler_tests.rs:88` `read_to_string().unwrap()` | Low | Medium | **Open** | C2-04 |

### 4.2 Language, backends and database

| ID | Risk | Evidence | Severity | Likelihood | Status | Treatment |
|---|---|---|---|---|---|---|
| R-19 | WASM backend incomplete | Many `unsupported(...)` rejections (`wasm_backend.rs`) | Medium | High | **Open** | C1-09 |
| R-20 | Native backend limited | `docs/platform-support.md`: straight-line only | Low | High | **Open** | C4-05 / docs honesty |
| R-21 | NDB network drivers untested against live servers | No service containers in `ci.yml`; local evidence SQLite only | High | Medium | **Open** | C3-01 |
| R-22 | No live package registry | Local directory only (`pkg.rs:20`, `763`) | Medium | High | **Open** | C5-02 |
| R-23 | No coverage/signing/clean-machine gates | No coverage tooling; SHA-256 only; clean-machine test absent | High | High | **Open** | C7-01, C7-02, C5-01 |

### 4.3 Unknown or unverified

| ID | Risk | Why unknown | Next verification |
|---|---|---|---|
| R-24 | Conformance matrix accuracy | Not re-verified row by row | C4-02 |
| R-25 | Backup/restore correctness across drivers | No live driver evidence | C3-03 |
| R-26 | OpenAPI output accuracy | Generated document not validated here | C2-07 |
| R-27 | Desktop/mobile runtime evidence | No desktop adapter; Android launch unverified | C6-03, C6-05 |

### 4.4 Environment-blocked

| ID | Risk | Blocker |
|---|---|---|
| R-28 | iOS support absent/unverifiable | No macOS/Xcode environment |
| R-29 | Linux/macOS clean-machine readiness unproven | No clean-machine environments |

## 5. Verified-addressed detail

- **R-01:** `SiteContext::resolve_handler_path` rejects absolute paths and `..` components, canonicalizes both root and candidate, and requires the result to start with the canonical root. A dedicated test creates a symlink pointing outside the project and asserts rejection (`web.rs:1014`). It is conditional when the OS refuses symlink creation (Windows without privileges).
- **R-02:** `HandlerCache` stores entries in an insertion-order `VecDeque` plus `HashMap` and evicts the oldest while `entries.len() > capacity` (128). Failures are cached too, which is intentional (one error per handler, not per request).

## 6. Previously identified risks - reassessment summary

| Previous risk | Reassessment |
|---|---|
| Path traversal / symlink escape | Addressed (R-01) |
| Unbounded handler cache | Addressed (R-02) |
| Missing/insufficient handler timeout | Partially addressed - timeout returns 504, work continues (R-03) |
| Resource/request-size limits | Open for the server; stdlib HTTP has an 8 MB cap and 10 s timeout; DB pool is bounded (R-04) |
| VM/JS execution parity | Inherently partial - documented refusals, no harness (R-05) |

## 7. Treatment sequencing

1. **Phase 1 (P0):** R-06, R-07, R-04, R-09/R-10/R-11, R-03. These are the only risks that combine remote exploitability or unbounded resource growth with no compensating control.
2. **Phase 2:** R-08, R-13, R-14, R-15, R-16, R-18.
3. **Phase 3:** R-21, R-25.
4. **Phase 4:** R-05, R-19, R-24, R-26.
5. **Phase 5:** R-12, R-22.
6. **Phase 7:** R-23, R-17, R-27.

## 8. Residual risks and accepted unknowns

Even after Programme C, residual risks will remain: unverifiable environments (iOS, clean machines) until owner supplies them; third-party dependency risk (230 dependencies, currently advisory-clean); and inherent limits of the partial native/WASM backends. These must be listed in every release certification rather than hidden.

## 9. Review schedule

The register is re-reviewed at every phase gate and updated with evidence (verified, closed, or newly found). A risk is closed only with a test or artifact reference, never by assertion.
