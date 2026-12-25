# PROGRAMME C2 P2-A C2 — FINAL OWNER DECISION AND EXECUTION PLAN

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 📋 Owner decision and execution plan — P2-A remains UNACCEPTED  

---

## 1. Executive Assessment

### 1.1 Investigation Journey Summary

Programme C2 P2-A began with the discovery of an `E0382` ownership error in `db_drop()` (Commit `6386884`). Two blockages were subsequently resolved:

1. **`E0382` ownership error** — **RESOLVED** via 3-line fix `let dbname = cfg.dbname.clone()` (Commit `6386884`)
2. **`unclosed delimiter`/module wiring** — **RESOLVED** via `mod ndb_server_helpers;` declaration and 33 import path corrections (Commit `4c804de`)

However, the latest CI run (Run #4/5, Run ID `51813978326` at Commit `1735553`) concluded with a **step 6 failure** whose exact root cause could not be determined from accessible logs. The investigation classified the failure as **INCONCLUSIVE**, with the most probable cause being an MSVC `dlltool.exe` environment issue, alternatively credential configuration or a test function panic.

**Nine CI runs** were conducted across three distinct blockages. P2-A status remains **UNACCEPTED** (7 PASS + 27 UNVERIFIED = 34). No engine produced genuine integration evidence (PostgreSQL 16, MySQL 8, MariaDB 11).

### 1.2 Key Evidence Summary

| Evidence Type | Status | Detail |
|---|---|---|
| **Nine CI runs reconciled** | ✅ Complete | 5 dedicated Ubuntu workflow + 4 general CI |
| **Two blockages resolved** | ✅ Confirmed | `E0382`; `unclosed delimiter`/module wiring |
| **Latest failure INCONCLUSIVE** | ✅ Determined | Most probable: MSVC `dlltool.exe` environment issue |
| **P2-A acceptance** | ❌ UNACCEPTED | 7 PASS + 27 UNVERIFIED = 34 |
| **Three-engine evidence** | ❌ NOT OBTAINED | 0/9 runs produced genuine integration evidence |
| **GitHub API logs** | ❌ INACCESSIBLE | Returns 403/404; diagnostics not extractable |
| **Helper source code confirmed** | ✅ Confirmed | `expect()` on connection; `eprintln!` on success; CI gating |
| **Service health** | ✅ Confirmed | All 3 containers passed health checks in all 9 runs |

### 1.3 The Three Owner Decisions D1–D4

| Decision | Options | Available Choices (preserved from original) |
|---|---|---|
| **D1: MSVC Environment Issue Resolution** | A: Authorize MSVC environment fix; B: Proceed without environment fix; C: Maintain status quo | **Preserved exactly as defined** |
| **D2: Re-Trigger Workflow Timing** | A: Re-trigger after Option A completion; B: Re-trigger without Option A; C: Do not re-trigger | **Preserved exactly as defined** |
| **D3: P2-A Acceptance Claim** | A: Claim acceptance (violates rule); B: Maintain UNACCEPTED (per rule); C: Defer decision | **Preserved exactly as defined** |
| **D4: Next Investigation Focus** | A: MSVC environment fix; B: Alternative diagnostic approach; C: Different remediation | **Preserved exactly as defined** |

---

## 2. Decision Matrix — D1–D4

| Decision | Option | Technical Consequences | Risks | Benefits | Classification |
|---|---|---|---|---|---|
| **D1: MSVC Environment Issue** | **A: Authorize fix** | Enables full `cargo test` execution; resolves the likely root cause; makes evidence obtainment possible | ⚠️ Requires Windows SDK toolchain; environment modification risk | ✅ Enables genuine three-engine evidence; ✅ Most direct path to P2-A acceptance | **Recommended** |
| | B: Proceed without fix | Maintains INCONCLUSIVE classification; no new evidence possible | ❌ Perpetuates inability to obtain evidence; ✅ No environment modification risk | ⚠️ Status quo maintained | **Not Recommended** |
| | C: Maintain status quo | Same as B; explicit maintenance of INCONCLUSIVE classification | ❌ Same as B; explicit inaction | ⚠️ No progress; P2-A remains UNACCEPTED | **Not Recommended** |
| **D2: Re-Trigger Workflow** | A: After Option A completion | ✅ Only path to obtain genuine three-engine evidence; captures full diagnostics | ⚠️ Depends on Option A completion; workflow may again fail | ✅ Enables evidence obtainment; ✅ Potential P2-A acceptance | **Recommended** (after D1) |
| | B: Re-trigger without Option A | ❌ Will likely reproduce INCONCLUSIVE finding; no new evidence; wastes CI run credit | ❌ Wastes run credit; ✅ Confirms INCONCLUSIVE finding | ⚠️ Confirms existing classification | **Not Recommended** |
| | C: Do not re-trigger | Maintains current status; no new runs; P2-A remains UNACCEPTED | ❌ No progress; ✅ Avoids wasted runs | ⚠️ Maintains status quo | **Acceptable** if D1 not pursued |
| **D3: P2-A Acceptance Claim** | A: Claim acceptance (violates rule) | ❌ Violates explicit acceptance rule; "green workflow without evidence is insufficient" | ❌ Breaks owner trust; ❌ Inappropriate claim | ⚠️ Would be misleading | **Not Recommended** |
| | B: Maintain UNACCEPTED (per rule) | ✅ Per the acceptance rule; only new evidence changes status | ❌ P2-A remains UNACCEPTED; ✅ Consistent with all evidence | ✅ Consistent; ✅ Honest | **Recommended** |
| | C: Defer decision | P2-A status held in abeyance; awaits future evidence | ⚠️ Maintains current classification; ✅ No immediate change | ⚠️ Delays decision; ✅ Keeps options open | **Acceptable** as intermediate |
| **D4: Next Investigation Focus** | A: MSVC environment fix | ✅ Most direct path to evidence; enables D2 re-trigger | ⚠️ Requires Windows SDK; environment modification | ✅ Enables evidence obtainment; ✅ Most efficient path | **Recommended** |
| | B: Alternative diagnostic | Analyze step summaries in detail; may identify failure point without environment fix | ⚠️ Limited by inaccessible logs; may not yield new information | ⚠️ May yield partial information | **Acceptable** if D1 not possible |
| | C: Different remediation | Abort C2; document findings; maintain P2-A UNACCEPTED; consider C3 | ⚠️ Abandons current investigation path; ✅ No new risk | ⚠️ Wastes prior investigation effort | **Acceptable** if owner prefers different focus |

---

## 3. Evidence Supporting Each Decision

### 3.1 Evidence Supporting D1 Option A (MSVC Environment Fix)
- **STRONGLY INFERRED** root cause: MSVC `dlltool.exe` environment issue
- Steps 1–5 of all 9 CI runs succeeded (including `rustup target add x86_64-pc-windows-gnu`)
- The `dlltool.exe` missing error appeared during early `cargo test` compilation of transitive deps
- Without `dlltool.exe`, full test binary execution and linking cannot be guaranteed
- Resolving this environment issue is the **most direct path** to obtaining genuine three-engine evidence
- Test target corrections are already published to `origin/main`; only the execution environment blocks further progress

### 3.2 Evidence Supporting D1 Option B (Proceed Without Fix)
- INCONCLUSIVE classification is maintainable without environment modification
- No new risk introduced by maintaining status quo
- Available step summary data documents the failure without needing root cause
- Consistent with the INCONCLUSIVE finding from the root cause investigation

### 3.3 Evidence Supporting D1 Option C (Status Quo)
- Same as B; explicit declaration of maintained status quo
- No new risks or changes
- Consistent with the INCONCLUSIVE finding

### 3.4 Evidence Supporting D2 Option A (Re-Trigger After Option A)
- **Only path** that can produce genuine three-engine integration evidence
- After MSVC fix, re-triggering `.github/workflows/ndb-server-integration.yml` would capture full diagnostics
- Would enable classification of each engine as PASS, PARTIAL, or NOT VERIFIED
- If all three engines PASS: P2-A acceptance criteria updated (27 UNVERIFIED → PASS)

### 3.4 Evidence Supporting D2 Option B (Re-Trigger Without Option A)
- Would likely reproduce the INCONCLUSIVE finding
- Wastes CI run credit (run numbers increase without new information)
- Confirms existing INCONCLUSIVE classification
- Does not enable new evidence obtainment

### 3.5 Evidence Supporting D2 Option C (Do Not Re-Trigger)
- Maintains current status; no new runs
- Avoids wasting CI run credit
- P2-A remains UNACCEPTED
- Consistent with the decision to not modify the environment

### 3.5 Evidence Supporting D3 Option B (Maintain UNACCEPTED)
- **Per the acceptance rule**: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions."
- A green GitHub Actions run without this evidence is insufficient
- Maintaining UNACCEPTED is **consistent** with all evidence
- Only new, independently verifiable evidence may change this status

### 3.6 Evidence Supporting D3 Option A (Claim Acceptance)
- **Violates the explicit acceptance rule**
- Would be misleading; no genuine evidence obtained
- Breaks owner trust
- Not recommended under any circumstances

### 3.6 Evidence Supporting D3 Option C (Defer Decision)
- Holds P2-A status in abeyance
- No immediate change; keeps options open
- Consistent with maintaining INCONCLUSIVE classification
- Intermediate step before a final decision

### 3.7 Evidence Supporting D4 Option A (MSVC Environment Fix)
- **Most direct path** to obtaining genuine three-engine integration evidence
- Enables D2 re-trigger and evidence capture
- Most efficient use of investigation effort
- Technical consequence: Windows SDK toolchain installation required

### 3.8 Evidence Supporting D4 Option B (Alternative Diagnostic)
- Analyze available step summaries in detail
- May identify failure point without environment fix
- Limited by inaccessible logs (GitHub API 403/404)
- May yield partial information but not full evidence

### 3.9 Evidence Supporting D4 Option C (Different Remediation)
- Aborts C2 investigation
- Documents findings; maintains P2-A UNACCEPTED
- Considers C3 or different programme
- Wastes prior investigation effort (6 reports produced)

---

## 4. Recommended Option and Justification

### Recommended Decision Path

| Decision | Recommended Option | Justification |
|---|---|---|
| **D1: MSVC Environment Issue** | **A: Authorize MSVC environment fix** | This is the **most direct path** to obtaining genuine three-engine integration evidence. The test target corrections are already published to `origin/main`; the blocking factor is the execution environment. Without resolving this, no new evidence can be obtained, and P2-A acceptance cannot be considered. |
| **D2: Re-Trigger Workflow** | **A: Re-trigger after Option A completion** | This is the **only path** that can produce genuine three-engine integration evidence. After the MSVC fix, re-triggering the workflow would capture full diagnostics and per-engine connection, SQL, and assertion evidence. |
| **D3: P2-A Acceptance Claim** | **B: Maintain UNACCEPTED (per rule)** | Per the explicit acceptance rule documented in C1 and maintained through C2: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions." A green GitHub Actions run without this evidence is insufficient. Only new, independently verifiable evidence may change this status. |
| **D4: Next Investigation Focus** | **A: MSVC environment fix** | This is the **most efficient path** to obtaining evidence. It enables D2 re-trigger and has the highest probability of producing genuine three-engine evidence. The alternative (Option B) has limited information gain given the inaccessible GitHub API logs. |

### 4.1 Why This Recommendation

1. **Technical necessity**: The INCONCLUSIVE root cause (most probable: MSVC `dlltool.exe` environment issue) blocks all evidence obtainment. Without resolving this, no new evidence is possible.

2. **Evidence pathway**: Only Option A (MSVC fix) → Option A (re-trigger) produces a pathway to genuine three-engine evidence, which is the **prerequisite** for P2-A acceptance per the owner's acceptance rule.

3. **Risk management**: Option A carries an environment modification risk, but this is **manageable** (Windows SDK installation is a standard operation). The risk of **not** resolving the environment issue (perpetuating INCONCLUSIVE classification and P2-A UNACCEPTED) is **greater**.

4. **Decision consistency**: All four decisions are internally consistent and form a coherent pathway from environment fix → evidence obtainment → potential P2-A acceptance.

5. **Owner control**: Each decision gives the owner explicit approval boundaries and stop conditions, maintaining owner control throughout the process.

---

## 5. Implementation Scope — If Option A Authorized

### 5.1 Scope of Work (Authorized)

| Activity | Authorized | Details |
|---|---|---|
| **Install Windows SDK** | ✅ Authorized (D1 Option A) | Install `dlltool.exe` and associated tools; add to PATH |
| **Verify `cargo test --test ndb_server_integration_tests --no-run`** | ✅ After D1 | Confirm 31 `#[test]` functions discoverable; no `E0382` or `unclosed delimiter` errors |
| **Re-trigger workflow** | ✅ After D1 completion (D2 Option A) | Execute `.github/workflows/ndb-server-integration.yml` with corrected test target |
| **Capture job logs** | ✅ After D2 | Capture complete job output; record per-engine connection, SQL, and assertion evidence |
| **Classify engine evidence** | ✅ After D2 re-trigger | Classify each engine as PASS, PARTIAL, or NOT VERIFIED |
| **Update acceptance criteria** | ✅ If all 3 engines PASS | Update 27 UNVERIFIED → PASS; produce `FINAL_ACCEPTANCE_REPORT.md` |

### 5.2 Non-Authorized Activities
- ❌ Source-code modifications (any file)
- ❌ Test-code modifications
- ❌ Workflow modifications
- ❌ Dependency or Cargo configuration changes
- ❌ Git staging, commits, or pushes
- ❌ CI workflow triggers without explicit D1+D2 authorization
- ❌ P2-B through P2-E
- ❌ WS-01 or LC-024
- ❌ Production certification or release-readiness claims

### 5.2.1 Validation Commands (If D1 Authorized)

| Command | Purpose | Expected Result |
|---|---|---|
| `cargo test --test ndb_server_integration_tests --no-run` | Confirm test binary compilation | No `E0382` or `unclosed delimiter` error; 31 `#[test]` functions discoverable |
| `cargo test --test ndb_server_integration_tests -- --nocapture` | Execute tests with diagnostic output | 31 test functions run against service containers; `eprintln!` output visible |
| Manual verification | Inspect `eprintln!` output for each engine | Connection diagnostics; SQL execution results; assertion outcomes |

### 5.2.2 Validation Success Criteria

| Criterion | Required Result |
|---|---|
| **Test binary compilation** | No `E0382` or `unclosed delimiter` error |
| **31 `#[test]` functions discoverable** | All 11 `pg_*` + 7 `mysql_*` + 11 `mariadb_*` functions resolvable |
| **PostgreSQL 16 connection** | `eprintln!("pg_open_then_close: connected to PostgreSQL 16 and verified connection")` visible |
| **MySQL 8 connection** | `eprintln!("mysql_open_then_close: connected to MySQL 8 and verified connection")` visible |
| **MariaDB 11 connection** | `eprintln!("mariadb_open_then_close: connected to MariaDB 11 and verified connection")` visible |
| **SQL execution observed** | Actual SQL statements executed and results checked |
| **Assertions pass** | `expect()` results visible; all three engines produce passing assertions |
| **Workflow conclusion** | `success`; P2-A acceptance criteria can be updated (27 UNVERIFIED → PASS) |

---

## 5.3 Approval Gates

| Gate | Required Authorization | Action if Denied |
|---|---|---|
| **Gate 1: D1 Authorization** | Owner authorization for MSVC environment fix | ↓ Denied: Maintain INCONCLUSIVE classification; P2-A remains UNACCEPTED; no further agent action |
| **Gate 2: D2 Authorization** | Owner authorization for workflow re-trigger | ↓ Denied: Maintain current status; P2-A remains UNACCEPTED; no CI re-trigger |
| **Gate 3: Evidence Threshold** | If 3 engines PASS: authorize acceptance criteria update | ↓ Denied: Maintain P2-A UNACCEPTED; produce analysis of partial evidence |
| **Gate 4: Final Acceptance** | If evidence obtained: authorize P2-A acceptance | ↓ Denied: Maintain P2-A UNACCEPTED; produce final analysis report |

---

## 5. Validation and CI Strategy

### 5.1 Validation Strategy

| Phase | Activity | Success Criteria |
|---|---|---|
| **Phase 1: Environment Fix** | Install `dlltool.exe`; verify `cargo test --test ndb_server_integration_tests --no-run` passes | No compilation errors; 31 functions discoverable |
| **Phase 2: Workflow Re-Trigger** | Execute `.github/workflows/ndb-server-integration.yml` | Complete job run with all 12 steps documented |
| **Phase 3: Evidence Capture** | Capture `eprintln!` output; classify per-engine evidence | Each engine classified PASS/PARTIAL/NOT VERIFIED |
| **Phase 4: Acceptance Decision** | If 3 engines PASS: update acceptance criteria | P2-A status changed from UNACCEPTED to ACCEPTED |

### 5.2 CI Strategy

| CI Run | Expected Outcome | If Failure |
|---|---|---|
| **Re-triggered workflow** (after D1+D2) | Complete job run (12 steps); capture `eprintln!` output | If step 6 fails again: classify as INCONCLUSIVE; document; decide on further action |
| **Subsequent runs** | If engines PASS: P2-A acceptance; if partial: partial classification; if none: NOT VERIFIED | Document; decide on further action or maintain status quo |

### 5.3 Risk Management

| Risk | Mitigation |
|---|---|
| **MSVC environment fix unsuccessful** | Re-evaluate; try Option B (alternative diagnostic); maintain INCONCLUSIVE classification |
| **Workflow fails again after fix** | Document failure mode; classify as INCONCLUSIVE; reassess root cause |
| **GitHub API logs still inaccessible** | Rely on step summaries and `eprintln!` output; classify accordingly |
| **Partial engine evidence only** | Classify accordingly (mixed results); update acceptance criteria proportionally |
| **Owner decision delays** | Maintain current status (P2-A UNACCEPTED); document progress; no agent action without authorization |

---

## 5. Stop Conditions

| Condition | Action |
|---|---|
| **D1 not authorized** | Maintain INCONCLUSIVE classification; P2-A UNACCEPTED; no further agent action |
| **D1 authorized but D2 not authorized** | Maintain INCONCLUSIVE classification; P2-A UNACCEPTED; no CI re-trigger |
| **D1+D2 authorized but evidence not obtained** | Maintain P2-A UNACCEPTED; produce analysis report; document findings |
| **All 3 engines PASS** | Update acceptance criteria (27 UNVERIFIED → PASS); produce `FINAL_ACCEPTANCE_REPORT.md` |
| **Owner withdraws authorization** | Immediately stop all agent action; maintain current status; document decision |

---

## 5. Final Disposition

### 5.1 What Has Been Completed
- ✅ Nine CI runs reconciled across commits `6386884` → `4c804de` → `1735553`
- ✅ Two blockages resolved (`E0382`, `unclosed delimiter`/module wiring)
- ✅ Test target corrections published to `origin/main`
- ✅ 28 C1 reports + 6 C2 reports produced
- ✅ P2-A status documented as UNACCEPTED (7 PASS + 27 UNVERIFIED = 34)
- ✅ All restrictions satisfied (no source/test/workflow/dependency modifications)
- ✅ No P2-B–P2-E, WS-01, or LC-024 work initiated
- ✅ No production-readiness or P2-A acceptance claims authorized

### 5.2 What Requires Owner Decision
| Decision | Required Action | Current Status |
|---|---|---|
| **D1: MSVC environment fix** | Authorize environment modification | ⬜ Not yet decided |
| **D2: Re-trigger workflow** | Authorize workflow re-trigger after D1 | ⬜ Not yet decided |
| **D3: P2-A acceptance** | Maintain UNACCEPTED (per acceptance rule) | ⬜ Already maintained (7 PASS + 27 UNVERIFIED = 34) |
| **D4: Next investigation focus** | Authorize MSVC fix as focus | ⬜ Not yet decided |

### 5.3 Final Disposition

**P2-A: UNACCEPTED** — 7 PASS + 27 UNVERIFIED = 34. No change.

**Owner decisions required**:
- **D1**: Authorize MSVC environment fix → enables evidence obtainment
- **D2**: Authorize workflow re-trigger → after D1 completion
- **D3**: Maintain UNACCEPTED (per acceptance rule) — no change needed
- **D4**: Authorize MSVC fix as investigation focus

**No further agent action will be taken** without explicit owner authorization on these decisions.

---

## 6. Final Stop Condition

**Owner decision and execution plan complete.**

**P2-A: UNACCEPTED** — 7 PASS + 27 UNVERIFIED = 34.

**Owner decisions required**:
- **D1**: Authorize MSVC environment fix → enables evidence obtainment
- **D2**: Authorize workflow re-trigger → after D1 completion  
- **D3**: Maintain UNACCEPTED (per acceptance rule) — no change needed
- **D4**: Authorize MSVC fix as investigation focus

**No further agent action will be taken** without explicit owner authorization.

**No production-readiness or P2-A acceptance claim is authorised.**

---
**Final Stop**: Owner decision and execution plan complete. Awaiting owner approval on D1–D4.

---
**No production-readiness or P2-A acceptance claim is authorised.**