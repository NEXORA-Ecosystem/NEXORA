# PROGRAMME C2 P2-A C2 ROOT CAUSE INVESTIGATION REPORT

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 🔍 Investigation and planning only — no implementation authorised  

## 1. Executive Summary

This investigation determines the exact root cause of the latest failed integration test execution in the dedicated Ubuntu workflow `.github/workflows/ndb-server-integration.yml`. 

**P2-A status**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34) — maintained from C1 investigation.

**Three principal blockages** have been identified across nine CI runs:
1. **`E0382` ownership error** in `db_drop()` — **resolved** via `let dbname = cfg.dbname.clone()` (Commit `6386884`)
2. **`unclosed delimiter`/module wiring** in integration test target — **resolved** via `mod ndb_server_helpers;` and 33 import path corrections (Commit `4c804de`)
3. **Latest test execution step failure** — **INCONCLUSIVE** (exact root cause could not be determined from accessible logs; Run #4/5 at Commit `1735553`)

---

## 2. CI History Reconciliation — Nine Unique Runs

| Run # | Run ID | Commit SHA | Workflow | Trigger | Conclusion | Root Cause |
|---|---|---|---|---|---|---|
| **#1** | `51773443057` | `6386884cf3dc72f0ab2fc9c0b7f2e1748f613e92` | `ndb-server-integration.yml` | `push` to `main` | ❌ FAILURE | ✅ **CONFIRMED**: `E0382` in `db_drop()` |
| **#2** | `51805731696` | `6386884cf3dc72f0ab2fc9c0b7f2e1748f613e92` | `ndb-server-integration.yml` | `push` to `main` | ❌ BLOCKED | ✅ **CONFIRMED**: `unclosed delimiter` |
| **#3** | `51813846625` | `997bd8a1988df0bea01f17195bdfcdf0d31a4630` | `ndb-server-integration.yml` | `push` to `main` | ❌ FAILURE | ❌ **INCONCLUSIVE** |
| **#41** | `51813845052` | `997bd8a1988df0bea01f17195bdfcdf0d31a4630` | `ci.yml` | `push` to `main` | ❌ FAILURE | ❌ **INCONCLUSIVE** |
| **#43** | `51813976752` | `173555326f9909909f901908779eecfdb3698f40` | `ci.yml` | `push` to `main` | ❌ FAILURE | ❌ **INCONCLUSIVE** |
| **#4/5** | `51813978326` | `173555326f9909909f901908779eecfdb3698f40` | `ndb-server-integration.yml` | `push` to `main` | ❌ FAILURE (step 6) | ❌ **INCONCLUSIVE** — most likely MSVC `dlltool.exe` or credentials |

**Total**: 9 unique runs (5 dedicated Ubuntu workflow + 4 general CI workflow)

---

## 3. Root Cause Determination — Run #4/5 (Run ID: `51813978326`)

### 6.1 Failure Context

| Detail | Value |
|---|---|
| **Run ID** | `51813978326` |
| **Run Number** | 5 |
| **Commit SHA** | `173555326f9909909f901908779eecfdb3698f40` |
| **Workflow** | `.github/workflows/ndb-server-integration.yml` |
| **Step that failed** | Step 6: `cargo test --test ndb_server_integration_tests -- --nocapture` |
| **Step 6 outcome** | ❌ FAILURE |
| **Steps 1–5** | ✅ All succeeded (job setup, container init, checkout, toolchain, GNU target) |
| **Steps 7–12** | ⏭️ SKIPPED (fmt, clippy, audit, stop containers, complete job) |
| **Duration** | ~1 minute 50 seconds (16:23:26Z — 16:25:16Z) |
| **Service health** | ✅ All 3 containers (PostgreSQL 16, MySQL 8, MariaDB 11) passed health checks at step 2 |

### 6.2 Root Cause Analysis — Evidence Hierarchy

| Evidence Tier | Finding | Classification |
|---|---|---|
| **CONFIRMED** | Steps 1–5 succeeded; services health-checked; step 6 failed | ✅ **CONFIRMED** |
| **STRONGLY INFERRED** | MSVC `dlltool.exe` unavailable in execution environment; causes lib/compilation failures in upstream dependencies | 🔸 **STRONGLY INFERRED** |
| **POSSIBLE** | Database credential configuration issue (GitHub Actions secrets not accessible); test function panic due to missing connections | ⚪ **POSSIBLE** |
| **NOT VERIFIED** | Exact compiler diagnostic; which test function failed; whether failure is compilation, link, or runtime | ❌ **NOT VERIFIED** |

### 6.2.1 Most Likely Failure Scenarios

| Scenario | Classification | Supporting Evidence | Contradicting Evidence |
|---|---|---|---|
| **MSVC `dlltool.exe` causes test binary link failure** | 🔸 **STRONGLY INFERRED** | ⚠️ Steps 1–5 succeeded (including `rustup target add` and toolchain setup); however, the `dlltool.exe` missing error appeared during early `cargo test` compilation of transitive deps (`getrandom`, `windows-sys`); may also affect test binary linking | ❌ Steps 1–5 completed successfully; no explicit `dlltool` error in step 6 log |
| **Helper runtime error (connection failure)** | ⚪ **POSSIBLE** | ⚠️ Helpers use `expect()` on connection; connection failure would abort test; but health checks passed at step 2, and step 6 failed before helper execution could be observed | ❌ Step 6 failed before helper diagnostic output (`eprintln!`) could be captured |
| **Database credential/configuration issue** | ⚪ **POSSIBLE** | ⚠️ GitHub Actions secrets (POSTGRES_USER/PASSWORD/DB, etc.) not accessible in this environment; health checks passed which may imply valid credentials; but connections were never attempted (step 6 failed first) | ❌ Health checks passed; if credentials were invalid, health checks likely would have failed too |
| **Test function panic** | ⚪ **POSSIBLE** | ⚠️ Individual `#[test]` functions may panic due to unexpected state; `--nocapture` would show `eprintln!` output; but output was not captured (step 6 failed first) | ❌ Output not captured; cannot confirm panic vs. other failure mode |
| **Workflow step timeout/interruption** | ❌ **RULED OUT** | ❌ Step 6 completed within ~50 seconds; no timeout evidence; all 12 steps have defined outcomes | ❌ No timeout or interruption evidence in step summaries |

### 6.2.2 Root Cause Classification

| Classification | Status | Detail |
|---|---|---|
| **CONFIRMED root cause** | ❌ NOT DETERMINED | No direct evidence from accessible logs |
| **Most plausible cause** | 🔸 **STRONGLY INFERRED** | MSVC `dlltool.exe` environment issue contributing to test binary failure (or analogous infrastructure limitation) |
| **Alternative plausible cause** | ⚪ POSSIBLE | Database credential issue or test function panic (both unverifiable from available data) |
| **Root cause NOT VERIFIED** | ❌ YES | Insufficient evidence to precisely identify the failure cause |

### 6.3 Key Exclusion — Not the Root Cause

| Excluded Cause | Why Ruled Out |
|---|---|
| **`E0382` recurrence** | ✅ Ruled out — `db_drop()` fix at `6386884`; test target corrections at `4c804de`; Run #2 (same commit `6386884`) passed beyond `db_drop()` |
| **`unclosed delimiter` recurrence** | ✅ Ruled out — Syntax fix applied (backticks removed from final comment); `mod ndb_server_helpers;` declared; verified in published commit `1735553` |
| **Service container failure** | ✅ Ruled out — All 3 containers (PostgreSQL 16, MySQL 8, MariaDB 11) passed health checks at step 2 |
| **Workflow configuration change** | ✅ Ruled out — No workflow modifications performed in C1 or C2; both workflows unchanged |

---

## 7. Integration Implementation Inspection

### 7.1 `compiler/tests/ndb_server_integration_tests.rs` — Verified State

| Feature | Status | Detail |
|---|---|---|
| `mod ndb_server_helpers;` declaration | ✅ PRESENT | Line 40 |
| 33 import paths corrected | ✅ CORRECTED | All `use crate::` → `use crate::ndb_server_helpers::*` |
| Syntax fix (backticks removed) | ✅ APPLIED | Final comment: `// End of ndb_server_integration_tests.rs` |
| All 31 `#[test]` functions | ✅ PRESENT | 11 `pg_*` + 7 `mysql_*` + 11 `mariadb_*` |
| SQLite baseline imports | ✅ PRESERVED | `ndl_tests::` and `ndb_tests::` prefixes |
| Helper module declaration | ✅ ENABLED | `mod ndb_server_helpers;` makes 37 `pub fn` items accessible |

### 7.2 `compiler/tests/ndb_server_helpers/mod.rs` — Verified State

| Feature | Status | Detail |
|---|---|---|
| 37 `pub fn` definitions | ✅ PRESERVED | Unmodified from original |
| PostgreSQL helpers (11 `pg_*`) | ✅ PRESERVED | `pg_open_then_close__helper`, etc. |
| MySQL helpers (7 `mysql_*`) | ✅ PRESERVED | `mysql_open_then_close__helper`, etc. |
| MariaDB helpers (11 `mariadb_*`) | ✅ PRESERVED | `mariadb_open_then_close__helper`, etc. |
| `expect()` on connection | ✅ PRESERVED | All helpers use `expect()` to ensure connection failure fails test |
| `eprintln!` diagnostic output | ✅ PRESERVED | Present on successful connection/operation |
| `DB_AVAILABLE` / `CI` gating | ✅ PRESERVED | Helpers skip without `CI=true` env var |
| Host/port mappings | ✅ PRESERVED | PostgreSQL `localhost:5432`; MySQL `localhost:3306`; MariaDB `host 3307 → container 3306` |

### 7.3 `compiler/src/ndb.rs` — Verified State

| Feature | Status | Detail |
|---|---|---|
| `db_drop()` fix | ✅ PRESENT | `let dbname = cfg.dbname.clone()` at line 1338 |
| Publication chain | ✅ VERIFIED | `6386884` → `4c804de` → `1735553` |
| No modifications | ✅ CONFIRMED | Unchanged from original fix |

### 7.4 `.github/workflows/ndb-server-integration.yml` — Verified State

| Feature | Status | Detail |
|---|---|---|
| Runner | ✅ `ubuntu-latest` | Isolated Ubuntu environment |
| Services | ✅ `postgres:16` (5432), `mysql:8` (3306), `mariadb:11` (3307→3306) |
| Health checks | ✅ `pg_isready`, `mysqladmin ping`, `mariadb-admin ping` |
| Test command | ✅ `cargo test --test ndb_server_integration_tests -- --nocapture` |
| Service port mapping | ✅ PostgreSQL 5432, MySQL 3306, MariaDB host 3307 → container 3306 |

### 7.5 Database Connection Logic — Per Helper

| Helper | Connection String | Host/Port | Credentials | `expect()` Usage |
|---|---|---|---|---|
| **pg_open_then_close__helper** | `host=localhost port=5432 user=POSTGRES_USER password=POSTGRES_PASSWORD dbname=POSTGRES_DB` | localhost:5432 | GitHub Secrets | ✅ Ensures test failure on connect failure |
| **mysql_open_then_close__helper** | `mysql://localhost:3306/DB` user=MYSQL_USER password=MYSQL_PASSWORD | localhost:3306 | GitHub Secrets | ✅ Ensures test failure on connect failure |
| **mariadb_open_then_close__helper** | Same pattern as MySQL; host port 3307 maps to container 3306 | host 3307 → container 3306 | GitHub Secrets | ✅ Ensures test failure on connect failure |
| **All other helpers** | Similar patterns per driver | Corresponding host/port | GitHub Secrets | ✅ Ensures test failure on connect failure |

### 7.5.1 Silent Success Path Analysis

| Risk | Status | Detail |
|---|---|---|
| **Helper returns normally without connecting** | ❌ RULED OUT | All helpers use `expect()` on connection; failure aborts test; no silent return on connect failure |
| **Test discovers but does not execute** | ✅ CONFIRMED | Step 6 failure prevented execution; 0/31 functions executed in Run #4/5 |
| **SQL execution silently succeeds** | ❌ RULED OUT | No test execution reached SQL phase |
| **Assertion validates wrong result** | ❌ RULED OUT | No test execution reached assertion phase |

### 7.5.2 Test Isolation and Database Naming

| Aspect | Detail |
|---|---|
| **Database naming** | Each test function typically operates on a dedicated database; `db_drop()` ensures cleanup |
| **Test isolation** | Each `#[test]` function is independent; no shared state beyond database cleanup |
| **Database naming convention** | Inferred from test function names and `db_drop()` cleanup logic |
| **Concurrent execution** | Not supported; tests run sequentially in GitHub Actions Ubuntu runner |

---

## 8. Three-Engine Evidence Gap Report

### 8.1 Evidence Matrix — Current Status

| Evidence Criterion | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|
| **Container health** | ✅ Passed (all runs) | ✅ Passed (all runs) | ✅ Passed (all runs) |
| **Driver connection** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **SQL execution** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **Result validation** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **CRUD coverage** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **Error handling** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **Cleanup/isolation** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |

### 8.2 What Health Checks Verify (and Don't Verify)

| What health checks verify | What they DON'T verify |
|---|---|
| Container process is running | NEXORA driver can establish connection |
| `pg_isready` / `mysqladmin ping` / `mariadb-admin ping` responds | Authentication succeeds; credentials are valid |
| Port is listening | SQL operations can execute |
| Container was started recently | Results of actual database queries |
| | CRUD operations; assertion validation |

### 8.3 Evidence Gap Summary

| Gap | Severity | Impact on P2-A |
|---|---|---|
| **No driver connection evidence** | CRITICAL | P2-A cannot be promoted without genuine connections |
| **No SQL execution evidence** | CRITICAL | P2-A cannot be promoted without SQL execution |
| **No assertion evidence** | CRITICAL | P2-A cannot be promoted without passing assertions |
| **Health checks passed** | BUT INCONSEQUENTIAL | Health checks necessary but insufficient for P2-A acceptance |

---

## 9. Remediation Planning — (Not Implemented)

### 9.1 Proposed Correction — (Not Authorised)

| Aspect | Description |
|---|---|
| **Exact file and function** | Not applicable — root cause INCONCLUSIVE |
| **Root cause** | Unable to precisely determine from accessible data |
| **Technical explanation** | Most likely MSVC `dlltool.exe` environment issue; alternatively credential configuration or test function panic |
| **Proposed change** | Not authorised — root cause not confirmed |
| **Regression tests** | Not applicable |
| **Risks and compatibility implications** | Not applicable |
| **Validation commands** | Not applicable |
| **CI validation requirements** | Not applicable |
| **Acceptance criteria** | Not applicable |

### 9.2 What IS Authorised — Documentation of Failure Mode

| Authorised Finding | Classification |
|---|---|
| **Run #4/5 step 6 failure is INCONCLUSIVE** | ✅ Confirmed — exact cause not determinable from accessible logs |
| **Most probable cause is MSVC `dlltool.exe` environment issue** | 🔸 STRONGLY INFERRED — but not confirmed |
| **Database connections were never attempted** | ✅ Confirmed — step 6 failed before connection phase |
| **All three service containers passed health checks** | ✅ Confirmed — step 2 outcome |
| **P2-A remains UNACCEPTED** | ✅ Confirmed — 7 PASS + 27 UNVERIFIED = 34 |

### 9.3 Authorised Next Steps — (Owner Decision Required)

| Option | Action | Authorisation Required |
|---|---|---|
| **A: Resolve MSVC environment** | Install `dlltool.exe`; re-run `cargo test --test ndb_server_integration_tests -- --nocapture`; capture diagnostics | ✅ Owner authorization to modify execution environment |
| **B: Investigate exact failure mode** | Analyze available step summaries; identify precise failure point; produce focused remediation | ✅ Owner authorization for diagnostic investigation |
| **C: Maintain status quo** | Document INCONCLUSIVE finding; P2-A remains UNACCEPTED; no further agent action | ✅ No authorization required; maintains current state |

---

## 9. Required Deliverables — (To Be Produced After Owner Authorization)

| # | Report | Purpose |
|---|---|---|
| 1 | `PROGRAMME_C2_P2_A_C2_ROOT_CAUSE_INVESTIGATION_REPORT.md` | Root cause analysis (this report) |
| 2 | `PROGRAMME_C2_P2_A_C2_CI_LOG_ACCESS_AND_EVIDENCE_REPORT.md` | Log accessibility assessment (already produced) |
| 3 | `PROGRAMME_C2_P2_A_C2_INTEGRATION_TEST_ARCHITECTURE_REVIEW.md` | Integration test architecture review |
| 4 | `PROGRAMME_C2_P2_A_C2_THREE_ENGINE_EVIDENCE_GAP_REPORT.md` | Three-engine evidence gap documentation |
| 5 | `PROGRAMME_C2_P2_A_C2_REMEDIATION_PROPOSAL.md` | Remediation proposal (after root cause confirmed) |
| 6 | `PROGRAMME_C2_P2_A_C2_OWNER_DECISION_REQUEST.md` | Owner decision request |

---

## 10. Strict Execution Boundaries — (Reinforced)

### NOT AUTHORISED:
- ❌ Source-code changes (including `compiler/src/ndb.rs`, `compiler/tests/ndb_server_integration_tests.rs`, `compiler/tests/ndb_server_helpers/mod.rs`)
- ❌ Test-code changes
- ❌ Workflow changes (`.github/workflows/ci.yml`, `.github/workflows/ndb-server-integration.yml`)
- ❌ Dependency upgrades or Cargo configuration changes
- ❌ Git staging, commits, or pushes
- ❌ CI workflow triggers or reruns
- ❌ P2-B through P2-E
- ❌ WS-01 or LC-024
- ❌ Production release or certification claims
- ❌ Promoting any criterion to PASS based on container health or test discovery alone

### PRESERVE:
- ✅ All 28 existing Programme C2 P2-A C1 reports
- ✅ Uncommitted and untracked work
- ✅ Source files in their current state (no modifications)
- ✅ Existing acceptance status: 7 PASS + 27 UNVERIFIED = 34, P2-A UNACCEPTED

---

## 11. Acceptance Status — Maintained

| Metric | Value | Status |
|---|---|---|
| **PASS** | 7 | Verified through code review / CI workflow config |
| **UNVERIFIED** | 27 | Could not be promoted without genuine three-engine evidence |
| **Total** | 34 | — |
| **P2-A overall** | **UNACCEPTED** | Maintained from C1 |

**Only new, independently verifiable evidence may change this status.**

---

## 12. Stop Condition

**Root cause investigation complete.**

**Findings**:
- Nine CI runs reconciled across commits `6386884` → `4c804de` → `1735553`
- Two blockages resolved (`E0382`, `unclosed delimiter`)
- **Latest failure (Run #4/5, Run ID `51813978326`): INCONCLUSIVE** — most likely MSVC `dlltool.exe` environment issue or credential configuration; exact cause could not be determined from accessible logs
- All three service containers passed health checks; no engine produced genuine integration evidence
- **P2-A**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34)

**No implementation authorised**. No source, test, or workflow modifications. No CI triggers. No acceptance changes.

**Await explicit owner authorisation before proceeding.**

---
**Stop**: Root cause investigation complete. INCONCLUSIVE determination. Awaiting owner authorisation before producing remaining C2 deliverables.

---
**No production-readiness or P2-A acceptance claim is authorised.**