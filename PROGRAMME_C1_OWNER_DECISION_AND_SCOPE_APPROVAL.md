# Programme C1 Owner Decision and Scope Approval

**Programme:** NEXORA Programme C | **Phase:** C1 - Secure Runtime Foundation
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1bf729355328f381b7825aeb88fb530db0`
**Assignment:** owner-decision recording, scope reconciliation and implementation authorisation (no code changes in this assignment)
**Status:** APPROVAL RECORD - all decisions recorded; U1 APPROVED (FS-1) by the owner. Implementation authority: Programme C1 only.

---

## 1. Purpose

This record resolves the two Phase C1 pre-implementation gate failures: the missing owner-approved D1-D5 decisions and the incorrect task-ID mapping in the earlier implementation prompt. It reconciles the decisions with `PROGRAMME_C_PHASE_1_PROPOSAL.md`, `PROGRAMME_C_IMPLEMENTATION_ROADMAP.md`, `PROGRAMME_C_WORKSTREAM_DEPENDENCY_MATRIX.md`, `PROGRAMME_C_SECURITY_AND_RISK_REGISTER.md` and `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md`, and states the exact approved scope.

No source code, test, dependency, workflow or Git state was modified in producing this record.

## 2. Baseline and repository integrity evidence

Command: `git status --short --branch` and `git rev-parse HEAD` (read-only).

```
## main...origin/main
 M CI_REMEDIATION_FINAL_REPORT.md
 M CR7_MACOS_CI_ROOT_CAUSE_REPORT.md
 M CR8_MACOS_CI_LOG_AND_RECURRENCE_REPORT.md
 M CR9_MULTI_FILE_RUNTIME_PARITY_REMEDIATION_REPORT.md
?? PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md
?? PROGRAMME_C_IMPLEMENTATION_ROADMAP.md
?? PROGRAMME_C_MASTER_ASSESSMENT_REPORT.md
?? PROGRAMME_C_PHASE_1_PROPOSAL.md
?? PROGRAMME_C_SECURITY_AND_RISK_REGISTER.md
?? PROGRAMME_C_TECHNICAL_ARCHITECTURE_REVIEW.md
?? PROGRAMME_C_WORKSTREAM_DEPENDENCY_MATRIX.md
fe5bfd1bf729355328f381b7825aeb88fb530db0
```

- HEAD matches the expected baseline `fe5bfd1` (VERIFIED).
- The four modified CR reports and the seven untracked Programme C documents are preserved owner/agent work; none was staged, committed, discarded or stashed.
- No Git operation was performed. The latest CI evidence remains run `51188526469` on `fe5bfd1` (7/7 jobs success).

## 3. Owner decisions D1-D5 (recorded)

### D1 - Session policy
- Absolute session TTL: **8 hours**.
- Idle timeout: **30 minutes**.
- Maximum session capacity: **10,000**.
- Expired sessions must never authenticate, even while their records remain in memory.
- Cleanup and eviction must be concurrency-safe.

### D2 - SSRF and filesystem enforcement
Adopted policy is the recommendation in `PROGRAMME_C_PHASE_1_PROPOSAL.md` (section 3, C1-03), whose exact wording of the three options is reproduced here verbatim:

> choose the default - (a) always block private/loopback/metadata, with an explicit opt-out for local development; (b) block only link-local/metadata by default and offer a strict mode; (c) strict mode on by default inside NUF server handlers only. Recommendation: (c) plus (b) for CLI programs, because it matches the actual threat model (untrusted input in a server) without breaking local development.

Therefore the adopted combination is **option (c) for NUF server handler outbound requests plus option (b) for CLI programs**:

| Context | Adopted policy |
|---|---|
| NUF handler outbound HTTP | **Strict (c):** reject loopback, private IPv4, private IPv6/ULA, link-local, reserved, unspecified and cloud-metadata destinations |
| CLI program outbound HTTP | **(b):** reject link-local and metadata destinations by default; loopback and private ranges allowed for local development; strict mode available as an opt-in |

SSRF enforcement requirements attached to this policy: validate at connection establishment (not only the URL string); validate resolved addresses; re-validate every redirect target before following it; handle IPv4-mapped IPv6 and alternative IP representations; document residual DNS-rebinding limitations.

The filesystem confined-root default is stated in section 5 (policy FS-1) and has been explicitly approved by the owner (U1 - APPROVED).

### D3 - Request limits
- Maximum request body: **2 MB** (configurable).
- Request timeout: **30 seconds** (configurable).
- Oversized requests rejected safely (HTTP 413, no uncontrolled allocation before the limit).
- Timeout handling must not claim that blocking VM execution has been cancelled when it has not.

### D4 - Handler concurrency
- Maximum concurrent handler executions: **2 x available CPU cores**.
- **No** instruction/step budget in this phase; introducing one requires separate approval.
- No unbounded handler queues or uncontrolled resource accumulation; overload must produce a predictable response.

### D5 - Source modification authority
Authorised modules, strictly for the approved Phase C1 tasks:
`compiler/src/nuf.rs`, `compiler/src/web.rs`, `compiler/src/handler.rs`, `compiler/src/stdlib.rs`, `compiler/src/vm.rs`
Associated tests may be added/modified where directly required. **No other source module may be modified without separate owner approval** (see U2 regarding `security.rs`).

## 4. Authoritative task mapping (corrected)

The mapping in the earlier implementation prompt is withdrawn. The authoritative mapping is:

| Task | Scope | Risks | Primary modules |
|---|---|---|---|
| C1-01 | Secure session token generation (CSPRNG) | R-06 | `nuf.rs` |
| C1-02 | Session lifecycle management (TTL, idle expiry, capacity, cleanup, cookie flags) | R-07 | `nuf.rs` (cookie construction may touch `web.rs`) |
| C1-03 | Wire `ssrf_check` into `std::http` and `safe_join` into `std::fs` | R-09, R-10, R-11 | `stdlib.rs` |
| C1-05 | Request body limits and request timeout | R-04, R-16 | `web.rs`, `nuf.rs` |
| C1-06 | Bounded handler execution (concurrency, timeout semantics) | R-03 | `handler.rs`, `vm.rs` |
| C2-04 | Adversarial integration tests for the hardened server | R-18 | `tests/web_tests.rs`, `tests/nuf_tests.rs` |

No task is moved between identifiers, and no additional task is added.

## 5. Approved scope

### Source-file scope (D5)

| File | Authorised use |
|---|---|
| `compiler/src/nuf.rs` | C1-01, C1-02, C1-05 (route layers), C1-03 policy context |
| `compiler/src/web.rs` | C1-02 cookie attributes if needed, C1-05 body limit/timeout layers |
| `compiler/src/handler.rs` | C1-06 bounded execution and timeout semantics |
| `compiler/src/stdlib.rs` | C1-03 SSRF/path enforcement at the http/fs operation boundary |
| `compiler/src/vm.rs` | C1-06 only, if execution-state support is required (no step budget) |

### Test-file scope
- `compiler/tests/web_tests.rs`, `compiler/tests/nuf_tests.rs` (C2-04 and direct task verification).
- In-module `#[cfg(test)]` tests inside the five authorised source files.
- No other test file may be modified without approval.

### Filesystem confined-root policy (FS-1) - stated for explicit confirmation
- **NUF handler context:** all `std::fs` operations are confined to the project root; absolute paths are rejected; symlink escapes rejected after canonicalisation; error messages must not disclose absolute host paths.
- **CLI program context:** relative paths are resolved from and confined to the current working directory; absolute paths keep today's behaviour (permitted) so existing programs are not broken; a strict mode is available for callers who want full confinement.
- **Compatibility statement:** no existing CLI program changes behaviour under FS-1; NUF handler filesystem access becomes confined (documented). This is the "no silent breaking change" default. Strict-by-default for CLI (rejecting absolute paths) is the alternative and would be a documented breaking change.
- **U1 - APPROVED by the owner (final for this C1 implementation):** FS-1 is adopted with these exact rules: (1) NUF handlers' filesystem access is confined to the project root; (2) CLI relative paths are confined to the current working directory; (3) CLI absolute paths remain unchanged; (4) strict filesystem mode remains opt-in. Implementation authority: Programme C1 only.

### Explicit exclusions
- C2-01 (PUT/PATCH/DELETE), C2-02 (persistent sessions/users), C2-03 (rate limiting), C2-05, C2-06, C2-07, C2-08.
- C1-04 capability sandbox, C1-07 TLS, C1-08 parity harness, C1-09 WASM, C1-10 resource accounting.
- Any change to `security.rs` unless separately approved (U2).
- Any dependency addition (e.g. TLS crates), workflow change, Git operation, or Phase C2 work.

## 6. Implementation dependencies

1. C1-01 -> C1-02 (final token format before lifecycle work).
2. C1-05 -> C1-06 (route limits before execution bounding).
3. C1-01..C1-06 -> C2-04 (adversarial tests verify the completed hardening).
4. C1-03 SSRF portion is independent; its filesystem portion depends on U1.

## 7. Acceptance criteria (mapped)

| ID | Criterion | Task |
|---|---|---|
| AC-01 | Session tokens use a verified CSPRNG source | C1-01 |
| AC-02 | Session expiry and invalidation enforced | C1-02 |
| AC-03 | Session capacity and cleanup bounded | C1-02 |
| AC-04 | SSRF protection enforced on actual outbound requests | C1-03 |
| AC-05 | Redirect and DNS-related SSRF bypasses addressed | C1-03 |
| AC-06 | Filesystem capability checks protect actual operations | C1-03 (FS-1) |
| AC-07 | Path traversal and symlink escape rejected | C1-03 (FS-1) |
| AC-08 | Request body limits enforced | C1-05 |
| AC-09 | Request execution bounded by approved timeout policy | C1-05, C1-06 |
| AC-10 | Blocking-execution limitation accurately documented and addressed as approved | C1-06 |
| AC-11 | Handler concurrency bounded | C1-06 |
| AC-12 | Existing NEXORA functionality intact | all |
| AC-13 | Focused and full workspace tests pass | all |
| AC-14 | fmt, clippy, audit, release build pass | all |
| AC-15 | Fresh Ubuntu/Windows/macOS CI passes | owner action (requires push) |

AC-15 cannot be satisfied by the agent alone: obtaining fresh CI evidence requires an owner commit/push. Local Windows validation does not establish macOS/Linux correctness.

## 8. Remaining uncertainties

| ID | Uncertainty | Impact | Resolution needed |
|---|---|---|---|
| U1 | FS confined-root default | C1-03 filesystem portion | **APPROVED:** FS-1 adopted by the owner (NUF confined to project root; CLI relative confined to cwd; CLI absolute unchanged; strict mode opt-in) |
| U2 | `security::ssrf_check` currently accepts a host string; resolved-IP validation and IPv6/mapped handling may require extending `security.rs`, which is outside D5 | C1-03 AC-05 | If required, a scope-extension request will be raised before touching `security.rs` |
| U3 | Redirect re-validation requires the HTTP client to observe redirects (the current `std::http` implementation may not follow redirects at all) | C1-03 AC-05 | Verify in source during implementation; if redirects are not followed, record that AC-05 is satisfied by not following redirects |
| U4 | Exact CI workflow runtime for AC-15 | Acceptance timing | Owner pushes and reports the run |

## 9. Implementation readiness recommendation

- **Ready:** all six tasks (C1-01, C1-02, C1-03, C1-05, C1-06, C2-04).
- **Gate status:** CLOSED - D1-D5 and U1 (FS-1) are recorded; implementation is authorised within the approved Programme C1 scope only.
- **Recommendation:** proceed with the authorised Phase C1 implementation. No Phase C2 work may begin without separate approval.

## 10. Attestation

- No source, test, dependency, workflow or Git state was changed.
- Existing owner work was preserved.
- This document does not overwrite any existing report.
