# Programme C2 Phase 2 Dependency and Risk Assessment

**Programme:** NEXORA Programme C2 | **Phase:** Phase 2 - Runtime Foundation Completion (WS-01)  
**Authorisation:** Assessment and planning only - no source, test, dependency, workflow or Git changes  
**Repository state:** `main` at `d29f131`, aligned with `origin/main`  
**Final decision:** Dependencies and risks recorded; implementation unauthorised pending owner approval

---

## 1. EXTERNAL DEPENDENCIES

### 1.1 Owner Approval Gates

| # | Dependency | Source | Decision Required | Gate Reference |
|---|---|---|---|---|
| **1** | **Phase 2 scope approval** (P2-A first, then P2-C/P2-D/P2-E) | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:124-132` (Decisions #1-7) | Owner explicitly approves Phase 2 scope and implementation prompt; six reports written locally, uncommitted. | Mandatory stop condition (Task 13, §14) |
| **2** | **CI workflow change** (services containers for DB integration tests) | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:129` (Decision #4) | Add `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` to `.github/workflows/ci.yml`; gate behind `needs: owner-approval` or labeled branch. | CI workflow change; no implementation without this gate. |
| **3** | **TLS dependency decision** (C2-01-T3) | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:128` (Decision #3) | Approve a TLS dependency when C2-01-T3 is proposed; adds supply-chain dependency. | P2-A does not add TLS, but owner must decide C2-01-T3 separately; informs Phase 2 scope. |
| **4** | **Desktop toolkit direction** (C2-06-T3) | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:130` (Decision #5) | Choose the desktop UI toolkit direction; owner macOS runner decision. | Not related to P2-A; documented for completeness; no impact on Phase 2. |
| **5** | **Registry protocol direction** (C2-05-T2) | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:131` (Decision #6) | Choose the registry protocol direction; owner direction on network registry. | Not related to P2-A; documented for completeness. |
| **6** | **Each later phase itself** (C2-P3 through C2-P7) | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:132` (Decision #7) | Approve each later phase separately. | P2-A is Phase 2; later phases await separate owner approval. |

### 1.2 Phase 1 Handover Dependencies (Satisfied)
| Dependency | Status | Evidence |
|---|---|---|
| **C2-04-T1** (spec reconciliation) | ✅ COMPLETED | `specifications/language-specification.md`, `specifications/language-conformance.md`, `docs/04-language-reference.md` reconciled with implemented/design split; 44 `LC-###` IDs permanent. |
| **C2-04-T2** (executable matrix) | ✅ COMPLETED | `compiler/tests/conformance_tests.rs` with 44 LC-### rows, matrix data, doc-consistency gate, 4 negative self-tests. |
| **C2-04-T5** (backend capability matrix) | ✅ COMPLETED | `specifications/backend-capability-matrix.md` published with VM/JS/WASM/Native per-backend status; `the_documented_matrices_match_this_harness` consistency test. |
| **Phase 1 CI green** | ✅ CONFIRMED | Runs `51539143940` and `51540479306` both 7/7 SUCCESS on Ubuntu/Windows/macOS. |
| **No production source change** | ✅ CONFIRMED | Per phase policy: no production source, dependency, lockfile, CI workflow or release file changed. |

### 1.3 Technical Dependencies (Code-Level, Behind Gates)

| # | Dependency | File | Gate | Owner Decision Required |
|---|---|---|---|---|
| **T1** | `DatabaseConfig` extension with `connect_timeout`, `statement_timeout`, `idle_timeout`, `pool_size`, `tls` | `compiler/src/ndb.rs:89-174` | Source code inspection gate (P2-C, not P2-A) | Only if P2-C authorised after P2-A; P2-A minimal scope does not require these fields. |
| **T2** | `with-server-tests` dev-feature in `Cargo.toml` | `compiler/Cargo.toml:15-18` | Feature-gate addition behind owner approval | Optional; default build unaffected. Only added if owner directs P2-C or later. |
| **T3** | `db:fresh --seed` double-seed fix | `compiler/src/cli.rs:2918-2935` | Source code inspection gate (P2-C, not P2-A) | May be addressed as separate PR; not required for P2-A minimal scope. |
| **T4** | Migration/advisory lock for concurrent `db:migrate` safety | `compiler/src/ndb.rs:1350-1389, 1765-1773` | Source code inspection gate (P2-C, not P2-A) | Only if P2-C authorised after P2-A; P2-A minimal scope does not require concurrent migration safety. |
| **T5** | `quote_ident` expansion beyond `CREATE/DROP DATABASE` | `compiler/src/ndb.rs:215-221` | Source code inspection gate (part of P2-A: quote-aware SQL splitting) | Included in P2-A minimal scope: fix `ndb.rs:249-262, 1102-1107` naive `;` split. |

---

## 2. INTERNAL DEPENDENCIES (WITHIN REPOSITORY)

### 2.1 Phase 1 → Phase 2 Dependencies (Confirmed Satisfied)

| Phase 1 Deliverable | Phase 2 Consumer | Status |
|---|---|---|
| **Reconciled spec** (`specifications/language-specification.md`) | P2-A: Provides authoritative "implemented" definition that integration tests must respect (every "implemented" row must name its test). | ✅ Phase 1 complete; spec reconciled; every "implemented" row names its test (C2-04-T1). |
| **Data-driven backend capability matrix** (`specifications/backend-capability-matrix.md`) | P2-A: Backend statuses (run/compile/diverges/n/a) are the target state; integration suite must not declare `run` for any driver unless evidence exists. | ✅ Phase 1 complete; matrix published; harness consistency test (`the_documented_matrices_match_this_harness`) enforces equality. |
| **Executable conformance harness** (`compiler/tests/conformance_tests.rs`) | P2-A: Ensures existing 1,365-test workspace suite stays green; conformance tests (11/11) pass; no test weakened or removed. | ✅ Phase 1 complete; workspace green (54 targets, 1376 passed, 0 failed). |
| **Doc-consistency gate** (`the_documented_matrices_match_this_harness`) | P2-A: Prevents drift between `backend-capability-matrix.md` and harness data; any new backend declaration must match harness data or gate fails. | ✅ Phase 1 complete; four `#[should_panic]` self-tests prove gate rejects missing row, mismatched construct, missing capability row, mismatched status. |

### 2.2 Workstream Dependency Edges (from `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md`)

| Edge | Task | Why it matters for P2-A |
|---|---|---|
| **C2-04-T1 → C2-01-T1** | Exposing `std::fs` to NXL must be specified first | P2-A does not address `std::fs` integration (deferred to WS-01/C2-01-T1); Phase 1 spec reconciliation provides the fs policy framework but P2-A does not implement NXL fs calls. |
| **C2-04-T5 → C2-01-T2** | Parity harness runs the declared matrix | P2-A provides driver evidence that feeds the parity harness (C2-01-T2); once drivers are verified, the harness can assert cross-backend behaviour. |
| **C2-01-T2 → C2-01-T7** | WASM completion verified by the harness | P2-A does not address WASM (deferred); but verified drivers inform C2-01-T7 scope once evidence is gathered. |
| **C2-02-T1 → C2-02-T2** | Persistence needs routing + live DB tests | P2-A provides live DB test evidence (PG/MySQL/MariaDB); C2-02-T2 (persistent sessions) can then build on verified driver connectivity. |
| **C2-03-T1 → C2-02-T2** | Live database services + owner-approved CI change | P2-A is the concrete implementation of C2-03-T1: adding live-server integration tests for PG/MySQL/MariaDB in CI. |
| **C2-03-T1 → C2-06-T1** | Enterprise app needs persistent auth and middleware | P2-A evidence enables enterprise app DB-backed auth; C2-06-T1 can then use verified drivers. |
| **C2-07-T1 + C2-05-T1 → C2-07-T3** | Release gate needs coverage and clean-machine evidence | P2-A adds integration test coverage (new suite); clean-machine evidence requires clean-machine install (C2-05-T1, separate phase). |
| **C2-05-T1 → C2-05-T4** | Signing follows registry protocol | P2-A does not address registry protocol (C2-05); separate phase. |

### 2.3 Critical Path Edges Involving P2-A

| Critical Edge | Description | P2-A Impact |
|---|---|---|
| **C2-04-T1 → C2-01-T1 → C2-01-T4 → C2-01-T5 → C2-01-T6** | Spec → fs exposure → capability defaults → cancellation design → fuel accounting | P2-A does not address fs exposure (C2-01-T1) or capability defaults (C2-01-T4); these are separate owner decisions. P2-A provides driver evidence that could inform C2-01-T4 once decided. |
| **C2-04-T1 → C2-01-T2 → C2-01-T7** | Spec → parity harness → WASM completion | P2-A provides driver evidence that feeds parity harness (C2-01-T2); once drivers verified, harness can assert cross-backend behaviour including WASM (C2-01-T7), but WASM subset completion is separate. |
| **C2-03-T1 → C2-02-T2 → C2-06-T1** | Live DB services → persistent sessions → enterprise app | P2-A is the concrete implementation of C2-03-T1; once drivers verified, C2-02-T2 (persistent sessions) and C2-06-T1 (enterprise app) can build on verified DB connectivity. |
| **C2-03-T1 → C2-06-T1 → C2-06-T2** | Persistent sessions → e-commerce app → mobile path | P2-A evidence enables DB-backed sessions; C2-06-T1 and C2-06-T2 can then use verified drivers for enterprise and mobile apps. |

---

## 3. RISK REGISTER CROSS-REFERENCE

### 3.1 Open Risks from `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md` — Phase 2 Impact

| ID | Category | Risk | Severity | Phase 2 Impact | Mitigation in P2-A |
|---|---|---|---|---|---|
| **SR-C2-01** | AuthZ / isolation | `security::Capabilities` is implemented and tested but enforced nowhere; the VM has no sandbox mode | High | P2-A does not address capability enforcement (deferred to C2-01-T4/WS-01); risk remains post-P2-A. | Documented as accepted residual; P2-A does not worsen. |
| **SR-C2-02** | Session/auth state | Sessions and users are in-memory only; restart logs everyone out; no shared store for multiple processes | High | P2-A does not address session persistence (deferred to WS-02/C2-02-T2); risk remains post-P2-A. | Documented as accepted residual; P2-A does not worsen. |
| **SR-C2-03** | Session security | The framework never emits the `nxl_session` cookie, so HttpOnly/Secure/SameSite are the application's responsibility | Medium | P2-A does not address cookie emission (deferred to WS-02/C2-02-T2); risk remains post-P2-A. | Documented as accepted residual; P2-A does not worsen. |
| **SR-C2-04** | Blocking operations | A timed-out handler keeps executing and holding a permit until it finishes; no cancellation | Medium | P2-A does not address cancellation design (C2-01-T5); risk remains post-P2-A. | Documented as accepted residual; P2-A does not worsen. |
| **SR-C2-05** | Thread/task isolation | Threads created by FFI or external libraries do not inherit the execution context | Medium | P2-A does not address FFI-thread context boundary (deferred to C2-01-T8/WS-01); risk remains post-P2-A. | Documented as accepted residual; P2-A does not worsen. |
| **SR-C2-07** | Network client | `std::http` is plaintext HTTP only; no TLS | Medium | P2-A **does not add TLS** (explicitly; TLS is C2-01-T3 separate decision). P2-A integration tests use plaintext connections only; TLS decision is owner-directed. | Documented: P2-A uses plaintext only; TLS decision separate. |
| **SR-C2-08** | NUF completeness | Only GET and POST are routed (no PUT/PATCH/DELETE) while the module header claims verbs are implemented | Medium | P2-A does not address NUF verb routing (deferred to WS-02/C2-02-T1); risk remains post-P2-A. | Documented as accepted residual; P2-A does not worsen. |
| **SR-C2-09** | Resource exhaustion | No rate limiting on the server (primitive exists, unwired) | Medium | P2-A does not add rate limiting (deferred to WS-02/C2-02-T3); risk remains post-P2-A. | Documented as accepted residual; P2-A does not worsen. |
| **SR-C2-11** | Database reliability | PostgreSQL/MySQL/MariaDB drivers have no live-server integration tests in CI; only SQLite is verified | High | **P2-A directly addresses this risk**: adds live-server integration tests for PG/MySQL/MariaDB in CI; turns "IMPLEMENTED BUT NOT VERIFIED" into evidence-based classification. | P2-A mitigation: integration suite green on all four engines; status update in `docs/06-ndb.md:5`. |
| **SR-C2-12** | Supply chain | Package trust is SHA-256 integrity against a local directory registry; no signature or trust root; no live registry | Medium | P2-A does not address package trust (deferred to C2-05-T2/WS-05); risk remains post-P2-A. | Documented as accepted residual; P2-A does not worsen. |
| **SR-C2-13** | Installer/update | Release artifacts are checksummed (SHA-256) but not signed; installer verifies the hash only | Medium | P2-A does not address signing (deferred to C2-07-T2/WS-07); risk remains post-P2-A. | Documented as accepted residual; P2-A does not worsen. |
| **SR-C2-21** | Backend parity | JS backend lacks several std namespaces (VM-only), so the same program behaves differently by target | Informational (declared) | P2-A addresses backend parity for NDDB drivers (PG/MySQL/MariaDB); JS parity is separate concern (C2-04-T5 already documents JS subset). | P2-A mitigation: NDDB drivers verified; JS subset documented in matrix as `diverges`/`n/a`. |

### 3.2 New Risks Introduced by P2-A

| # | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| **R1** | CI job hangs on slow server startup. | Medium | Job timeout; flaky CI. | Health check with 60s timeout; fail fast if unresponsive; document expected startup times. |
| **R2** | Test credentials leaked in GitHub Actions logs. | Low | Credential exposure; potential unauthorized database access. | Use GitHub Actions secrets only; no credentials in source or test file body; `cargo audit` clean. |
| **R3** | Existing user migration files break from `make_migration` timestamp precision change (if P2-C follows). | Medium | Users cannot compile migration files; support burden. | Provide migration script; document as corrected behaviour; opt-in via feature flag; deprecation period (2 phases minimum). |
| **R4** | `db:fresh --seed` behaviour change surprises users (if P2-C follows). | Low-Medium | Users see different seed results; confusion. | Document as corrected behaviour; provide upgrade path; deprecation period. |
| **R5** | `quote_ident` expansion introduces identifier validation edge cases (P2-A). | Low | Programs fail to compile; regression. | Allowlist-based; extensive regression test suite (existing 1,365 tests + new integration tests); gradual rollout; owner review of edge cases. |

**Net risk impact: P2-A directly mitigates SR-C2-11 (High → resolved with evidence); all other open risks remain as accepted residuals (P2-A does not worsen any).**

### 3.3 Risk Comparison: P2-A vs Baseline

| Metric | Baseline (Phase 1 accepted) | After P2-A (if successful) | Change |
|---|---|---|---|
| **SR-C2-11 (DB reliability)** | High — no live-server integration tests; only SQLite verified. | **Resolved with evidence** — integration suite green on PG/MySQL/MariaDB in CI. | **Improved** (High → resolved). |
| **All other SR-C2 IDs** | As recorded (3 High, 9 Medium, 4 Low/Informational, 1 Unknown). | Unchanged — P2-A does not modify any other risk. | **No change**. |
| **New risks (R1-R5)** | 0 (baseline). | Up to 5 (R1-R5, mostly low likelihood). | **Added but mitigated** by gates and mitigations. |
| **Overall risk profile** | 16 open risks (3 High, 9 Medium, 4 Low/Informational, 1 Unknown). | 15 open risks (2 High residual: SR-C2-01/02; SR-C2-11 resolved) + up to 5 new low-impact risks. | **Net improvement** (SR-C2-11 resolved; all other residuals unchanged). |

---

## 4. PRESERVATION VERIFICATION

### 4.1 Eight Preserved Initiation Reports — Status at Inspection

| # | File | Bytes | Tracking | Status |
|---|---|---|---|---|
| 1 | `PROGRAMME_C2_ACCEPTANCE_AND_RELEASE_CRITERIA.md` | 6696 | untracked | Intact; unchanged from initiation assessment. |
| 2 | `PROGRAMME_C2_CURRENT_STATE_AUDIT.md` | 12748 | untracked | Intact; unchanged from initiation assessment. |
| 3 | `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md` | 15353 | untracked | Intact; unchanged from initiation assessment. |
| 4 | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md` | 10636 | untracked | Intact; unchanged from initiation assessment. |
| 5 | `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md` | 8081 | untracked | Intact; unchanged from initiation assessment. |
| 6 | `PROGRAMME_C2_TECHNICAL_ARCHITECTURE_ASSESSMENT.md` | 8445 | untracked | Intact; unchanged from initiation assessment. |
| 7 | `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md` | 5831 | untracked | Intact; unchanged from initiation assessment. |
| 8 | `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` | 6491 | tracked (`d29f131`, `9c7f101`) | Tracked in Phase 1 closure commit; unchanged since. |

### 4.2 Mandatory Preservation Rules — Compliance Verified
- ✅ No overwrite, delete, rename, stage or commit any of the eight+ initiation reports.
- ✅ No inclusion in new implementation or documentation changes.
- ✅ This assessment written locally and uncommitted (per Task 4 mandatory stop condition).
- ✅ `git status --porcelain=v1 -b` confirms only untracked initiation reports + this assessment + `PROGRAMME_C2_PHASE_1_FINAL_CLOSURE_VERIFICATION_REPORT.md` (all uncommitted).
- ✅ No unintended files committed.

### 4.3 Phase 1 Reports — Status
- ✅ `PROGRAMME_C2_PHASE_1_COMPLETION_REPORT.md` — tracked, commit `d29f131`.
- ✅ `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` — tracked, commit `d29f131`.
- ✅ Both modified only in Phase 1 closure; no Phase 2 changes.

---

## 5. MANDATORY STOP CONDITION (Reiterated)

After completing this dependency and risk assessment:

- **STOP.**
- Do not implement Phase 2.
- Do not start WS-01 or fix LC-024.
- Do not commit, push or publish any files.
- Submit the proposal for owner review.
- Wait for explicit written approval of the Phase 2 scope and implementation prompt.

**All eight preserved initiation reports remain untouched.** No source code was modified. No tests were modified. No dependencies were changed. No Git operations were performed.

---