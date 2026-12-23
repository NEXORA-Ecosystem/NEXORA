# Programme C Phase 1 Proposal - Runtime and Web-Security Hardening

**Programme:** NEXORA Programme C | **Baseline:** `fe5bfd1` | **Status:** PROPOSED - awaiting owner approval
**Reference documents:** `PROGRAMME_C_MASTER_ASSESSMENT_REPORT.md`, `PROGRAMME_C_IMPLEMENTATION_ROADMAP.md`, `PROGRAMME_C_SECURITY_AND_RISK_REGISTER.md`, `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md`
No implementation has started; this document requests authorisation only.

---

## 1. Scope

Phase 1 closes the P0 security and resource risks that are reachable from an untrusted HTTP client or an untrusted URL/path in a NUF application, plus the related integration tests:

| Task | Risk | One-line scope |
|---|---|---|
| C1-01 | R-06 | Session tokens from the CSPRNG |
| C1-02 | R-07 | Session TTL, idle expiry, bounded capacity, cookie flags |
| C1-03 | R-09, R-10, R-11 | Wire `ssrf_check` into `std::http` and `safe_join` into `std::fs` (policy per owner decision D2) |
| C1-05 | R-04, R-16 | Explicit body limit and request timeout layers |
| C1-06 | R-03 | Bound handler execution; document non-cancellable semantics |
| C2-04 | R-18 | Adversarial integration tests covering the above |

Explicitly **not** in Phase 1: PUT/PATCH/DELETE (C2-01), persistent auth (C2-02), capability sandbox (C1-04), TLS (C1-07), parity harness (C1-08), WASM (C1-09), database work, registry, mobile/desktop, release engineering.

## 2. Why these tasks first

They are the only open risks in the register that combine (a) remote or untrusted-input reachability with (b) no compensating control and (c) a small, well-bounded fix. The CI baseline is green (`51188526469`), so regressions are detectable. Every task has a concrete evidence source already recorded (see register section 4.1).

## 3. Task detail

### C1-01 - Session token CSPRNG
- **Defect:** `SessionStore::token` hashes (pid, nanos) with `DefaultHasher` (`nuf.rs:299-311`) - predictable and not intended for tokens.
- **Correction direction:** use `security::generate_token` (CSPRNG, hex) with at least 128 bits; keep the collision loop as defence in depth.
- **Files:** `compiler/src/nuf.rs`.
- **Tests:** 10,000 tokens distinct; alphabet/length asserted; existing session/auth tests unchanged and passing.
- **Acceptance:** no `DefaultHasher` token path remains; test counts recorded.

### C1-02 - Session lifecycle
- **Defect:** sessions never expire and the map is unbounded (`nuf.rs:289-341`).
- **Correction direction:** absolute TTL + idle timeout with configurable defaults; bounded capacity with eviction; `last_seen` update on access; cookie attributes (HttpOnly, SameSite; Secure when configured).
- **Files:** `compiler/src/nuf.rs` (and cookie construction in `web.rs` if needed).
- **Tests:** expired session rejected; idle-expired rejected; capacity eviction; cookie attribute assertions.
- **Owner decision D1:** TTL values and capacity default.

### C1-03 - Wire path/SSRF checks into stdlib
- **Defect:** `security::ssrf_check` and `security::safe_join` have no call sites outside `security.rs`.
- **Correction direction:** `std::http` validates the target host (and resolved IPs) before connecting; `std::fs` operations confine user-supplied relative paths to a configured root. Because NEXORA is also a general-purpose language whose tests and users legitimately call `127.0.0.1`, the enforcement mode must be a policy, not a hard-coded block.
- **Owner decision D2:** choose the default - (a) always block private/loopback/metadata, with an explicit opt-out for local development; (b) block only link-local/metadata by default and offer a strict mode; (c) strict mode on by default inside NUF server handlers only. Recommendation: (c) plus (b) for CLI programs, because it matches the actual threat model (untrusted input in a server) without breaking local development.
- **Files:** `compiler/src/stdlib.rs` (http, fs), `compiler/src/security.rs` if the check needs resolved-IP support.
- **Tests:** private/loopback/metadata rejected where the policy says so; `../` and absolute paths rejected; legitimate local-server tests still pass under the documented mode.

### C1-05 - Body limit and request timeout
- **Defect:** no `DefaultBodyLimit`/timeout anywhere in `compiler/src`.
- **Correction direction:** configure axum `DefaultBodyLimit` (default e.g. 2 MB, per-route override configurable in `nxl.toml`) and a request timeout layer (e.g. 30 s) for all routes.
- **Files:** `compiler/src/web.rs`, `compiler/src/nuf.rs`.
- **Tests:** oversized body -> 413; slow handler -> timeout response; normal route unaffected.
- **Owner decision D3:** default limit/timeout values.

### C1-06 - Bounded handler execution
- **Defect:** a timed-out handler's `spawn_blocking` closure keeps running (`handler.rs:241-251`).
- **Correction direction:** (i) a semaphore bounding concurrent handler executions with an explicit rejection response when saturated; (ii) documented semantics that the timeout bounds the response while the VM task is allowed to finish; (iii) optional cooperative step budget via the existing VM step policy. A killable worker is out of scope unless the owner wants it.
- **Files:** `compiler/src/handler.rs`, `compiler/src/vm.rs`.
- **Tests:** saturation test (N+1 concurrent slow handlers -> rejection, capacity released); timed-out handler eventually releases its permit.
- **Owner decision D4:** concurrent-handler limit and whether a step budget is required.

### C2-04 - Adversarial integration tests
- **Scope:** extend `web_tests.rs`/`nuf_tests.rs` with traversal, oversized body, slow handler, expired/forged session, and unauthenticated WebSocket cases (the last only if C2-06 moves into scope later; otherwise skip).
- **Acceptance:** all pass on the 3-OS CI matrix; no test weakened or ignored.

## 4. Out of scope (explicit)

C2-01 verbs, C2-02 persistence, C2-03 rate limit, C1-04 capability sandbox, C1-07 TLS, C1-08 parity, C1-09 WASM, C3-*, C4-*, C5-*, C6-*, C7-* (except using existing CI).

## 5. Owner decisions required before start

| ID | Decision | Recommendation |
|---|---|---|
| D1 | Session TTL, idle timeout, capacity | 8 h absolute, 30 min idle, 10,000 sessions (server default) |
| D2 | SSRF/path enforcement default | NUF handlers strict; CLI programs block link-local/metadata, allow loopback |
| D3 | Body limit and request timeout defaults | 2 MB body, 30 s request timeout |
| D4 | Handler concurrency limit; step budget? | Limit = 2 x CPU cores; no step budget initially |
| D5 | Approval to modify `nuf.rs`, `web.rs`, `handler.rs`, `stdlib.rs`, `vm.rs` under this phase | Required |

## 6. Validation plan

All of `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md` section 3 (fmt, clippy, audit, focused tests, full workspace, release build, CI) plus the specific tests in section 3 above. Baseline counts to preserve: 53 workspace targets, 1,332 passed, 0 failed, 0 ignored.

## 7. Security assessment

- C1-01/C1-02 remove two remote-adjacent risks (predictable tokens, memory growth).
- C1-03 adds a defence layer whose default policy must not silently break local development; the policy decision is the main risk.
- C1-05/C1-06 reduce DoS exposure without changing language semantics.
- No change weakens an existing test; new tests are adversarial.
- Risk of regression: medium in `stdlib.rs` (widely used); mitigated by full workspace and CI.

## 8. Deliverables

1. Focused + regression tests for each task.
2. Full workspace validation log and CI run.
3. A phase completion report with the evidence record from section 6 of the acceptance criteria.
4. Updated risk register entries marked closed with evidence.
5. No Git operation by the agent; publication is a separate owner decision.

## 9. Effort

Rough: 8-16 engineer-days for C1-01, C1-02, C1-03, C1-05, C1-06 and C2-04, assuming decisions D1-D5 are made promptly. Not a commitment.

## 10. Definition of done

The eleven governance items from the Programme C initiation, plus: every Phase 1 task accepted against its criteria, register updated, and CI green on the pushed commit.

## 11. Approval request

Owner approval is requested for Phase 1 scope as defined above. Without approval, no implementation begins. On approval, the agent must record the baseline, implement only the approved tasks, and stop at the phase boundary for owner acceptance before Phase 2.
