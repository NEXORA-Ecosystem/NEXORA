# PROGRAMME C2 P2-A C2 Three-Engine Evidence Gap Report

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 🔍 Investigation only — no implementation authorised  

## 1. Executive Summary

This report documents the three-engine evidence gap — the absence of genuine PostgreSQL 16, MySQL 8, and MariaDB 11 integration evidence despite service container health checks passing in all nine CI runs.

**P2-A status**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34) — maintained from C1 investigation.

**Key finding**: All three service containers (PostgreSQL 16, MySQL 8, MariaDB 11) started and passed health checks in every run, but **no** engine produced genuine integration evidence (driver connections, SQL execution, result validation, or assertions).

---

## 2. Evidence Gap Per Engine

### 2.1 PostgreSQL 16 (11 `pg_*` tests)

| Evidence Criterion | Status | Detail |
|---|---|---|
| **L0: Container health** | ✅ Passed | `pg_isready` passed in all 9 runs (step 2) |
| **L1: Driver connection** | ❌ NOT VERIFIED | Test step 6 failed before connection could be established; `eprintln!` output not captured |
| **L2: SQL execution** | ❌ NOT VERIFIED | Not reached; test step failure prevented SQL operations |
| **L3: Result retrieval** | ❌ NOT VERIFIED | Not reached; no test execution |
| **L4: Assertions** | ❌ NOT VERIFIED | Not reached; no test execution |
| **L4: CRUD coverage** | ❌ NOT VERIFIED | Not reached; no test execution |
| **L5: Error handling** | ❌ NOT VERIFIED | Not reached; no test execution |
| **Overall classification** | ❌ NOT VERIFIED | — |

**Key finding**: PostgreSQL 16 service health checks passed in all 9 CI runs, but the test execution step (step 6) failed before any driver connection could be established. No genuine PostgreSQL 16 integration evidence was obtained in any run.

### 2.2 MySQL 8 (7 `mysql_*` tests)

| Evidence Criterion | Status | Detail |
|---|---|---|
| **L0: Container health** | ✅ Passed | `mysqladmin ping` passed in all 9 runs (step 2) |
| **L1: Driver connection** | ❌ NOT VERIFIED | Test step 6 failed before connection could be established |
| **L2: SQL execution** | ❌ NOT VERIFIED | Not reached; test step failure prevented SQL operations |
| **L3: Result retrieval** | ❌ NOT VERIFIED | Not reached; no test execution |
| **L4: Assertions** | ❌ NOT VERIFIED | Not reached; no test execution |
| **L4: CRUD coverage** | ❌ NOT VERIFIED | Not reached; no test execution |
| **L5: Error handling** | ❌ NOT VERIFIED | Not reached; no test execution |
| **Overall classification** | ❌ NOT VERIFIED | — |

**Key finding**: MySQL 8 service health checks passed in all 9 CI runs, but the test execution step failed before any driver connection could be established. No genuine MySQL 8 integration evidence was obtained in any run.

### 2.3 MariaDB 11 (11 `mariadb_*` tests)

| Evidence Criterion | Status | Detail |
|---|---|---|
| **L0: Container health** | ✅ Passed | `mariadb-admin ping` passed in all 9 runs (step 2) |
| **L1: Driver connection** | ❌ NOT VERIFIED | Test step 6 failed before connection could be established |
| **L2: SQL execution** | ❌ NOT VERIFIED | Not reached; test step failure prevented SQL operations |
| **L3: Result retrieval** | ❌ NOT VERIFIED | Not reached; no test execution |
| **L4: Assertions** | ❌ NOT VERIFIED | Not reached; no test execution |
| **L4: CRUD coverage** | ❌ NOT VERIFIED | Not reached; no test execution |
| **L5: Error handling** | ❌ NOT VERIFIED | Not reached; no test execution |
| **Overall classification** | ❌ NOT VERIFIED | — |

**Key finding**: MariaDB 11 service health checks passed in all 9 CI runs, but the test execution step failed before any driver connection could be established. No genuine MariaDB 11 integration evidence was obtained in any run.

---

## 3. Evidence Gap Summary Table

| Evidence Criterion | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|
| **L0: Container health** | ✅ Passed (9/9 runs) | ✅ Passed (9/9 runs) | ✅ Passed (9/9 runs) |
| **L1: Driver connection** | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) |
| **L2: SQL execution** | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) |
| **L3: Result retrieval** | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) |
| **L4: Assertions** | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) |
| **L5: CRUD coverage** | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) |
| **L6: Error handling** | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) | ❌ NOT VERIFIED (0/9 runs) |
| **Overall per-engine classification** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |

**Summary**: Across all 9 CI runs, **0** engine-produced integration evidence was obtained. All three engines are classified as **NOT VERIFIED**. The sole evidence obtained in every run was container health checks passing.

---

## 3. What Health Checks Verify (and Don't Verify)

| What health checks verify | What they DON'T verify |
|---|---|
| Container process is running | NEXORA driver can establish connection |
| `pg_isready` / `mysqladmin ping` / `mariadb-admin ping` responds | Authentication succeeds; credentials are valid |
| Port is listening | SQL operations can execute |
| Container was started recently | Results of actual database queries |
| | CRUD operations; assertion validation |

---

## 3. Root Cause of Evidence Gap

### 3.1 Primary Gap — Test Step Failure

| Detail | Finding |
|---|---|
| **Run where gap observed** | All 9 CI runs (particularly Run #4/5 at `1735553`) |
| **Step that failed** | Step 6: `cargo test --test ndb_server_integration_tests -- --nocapture` |
| **Outcome** | ❌ FAILURE |
| **Why gap exists** | Test step failed before any driver connections could be established; `eprintln!` diagnostic output not captured |
| **Why gap persists** | Exact failure cause INCONCLUSIVE — most likely MSVC `dlltool.exe` environment issue or credential configuration; not determinable from accessible logs |

### 3.2 Secondary Gap — Log Inaccessibility

| Detail | Finding |
|---|---|
| **GitHub API logs** | Return 403/404; diagnostic output not retrievable |
| **Step summaries** | Available (12 steps per run); outcomes known but diagnostics not extractable |
| **`eprintln!` output** | Not captured; test step failed before diagnostic visibility |
| **Compiler diagnostics** | Not extractable from available data |
| **Impact** | Root cause of Run #4/5 step 6 failure classified INCONCLUSIVE |

### 3.3 Historical Gap Resolution

| Run | Gap | Resolution |
|---|---|---|
| **Run #1** (`E0382`) | Ownership error in `db_drop()` | ✅ **RESOLVED** — 3-line fix `let dbname = cfg.dbname.clone()` (Commit `6386884`) |
| **Run #2** (`unclosed delimiter`) | Syntax error in test target | ✅ **RESOLVED** — `mod ndb_server_helpers;` + 33 import path corrections (Commit `4c804de`) |
| **Run #3–#5** (latest) | Test step failure | ❌ **PERSISTS** — INCONCLUSIVE; no resolution yet |

---

## 4. Evidence Gap — Root Cause Analysis

### 4.1 Most Plausible Cause — MSVC Environment Issue

| Argument | Supporting Evidence | Contradicting Evidence |
|---|---|---|
| **MSVC `dlltool.exe` unavailable** | ⚠️ Steps 1–5 succeeded (including `rustup target add x86_64-pc-windows-gnu`); the `dlltool.exe` missing error appeared during early `cargo test` compilation of transitive deps (`getrandom`, `windows-sys`); may also affect test binary linking | ❌ Steps 1–5 completed successfully; no explicit `dlltool` error visible in step 6 log |
| **Most probable cause** | 🔸 **STRONGLY INFERRED** — environment limitation preventing test binary execution or linking | |

### 4.2 Alternative Plausible Cause — Credential Configuration

| Argument | Supporting Evidence | Contradicting Evidence |
|---|---|---|
| **GitHub Actions credentials misconfigured** | ⚠️ Secrets (POSTGRES_USER/PASSWORD/DB, etc.) not accessible in this environment; health checks passed which may imply valid credentials; but connections were never attempted (step 6 failed before connection phase) | ❌ Health checks passed; if credentials were genuinely invalid, health checks likely would have failed too |
| **Less probable** | | |

### 4.2 Alternative Plausible Cause — Test Function Panic

| Argument | Supporting Evidence | Contradicting Evidence |
|---|---|---|
| **Individual `#[test]` function panic** | ⚠️ May panic due to unexpected state; `--nocapture` would show `eprintln!` output; but output was not captured (step 6 failed first) | ❌ Output not captured; cannot confirm panic vs. other failure mode |
| **Less probable** | | |

---

## 4.2 Root Cause Classification

| Classification | Status | Detail |
|---|---|---|
| **CONFIRMED root cause** | ❌ NOT DETERMINED | No direct evidence from accessible logs |
| **Most plausible cause** | 🔸 **STRONGLY INFERRED** | MSVC `dlltool.exe` environment issue contributing to test binary failure (or analogous infrastructure limitation) |
| **Alternative plausible cause** | ⚪ POSSIBLE | Database credential issue or test function panic (both unverifiable from available data) |
| **Root cause NOT VERIFIED** | ❌ YES | Insufficient evidence to precisely identify the failure cause |

---

## 5. Evidence Gap — What Would Suffice

| Evidence Type | Required to Classify Engine as PASS |
|---|---|
| **L1: Driver connection** | `eprintln!` output showing successful NEXORA connection (e.g., `"pg_open_then_close: connected to PostgreSQL 16 and verified connection"`) |
| **L2: SQL execution** | Visible SQL statement execution and result retrieval (e.g., query results, row counts) |
| **L3: Result validation** | Verified data values from executed SQL |
| **L4: Assertions** | `expect()` outcomes visible; passing assertions clearly marked |
| **L5: CRUD coverage** | Insert/Update/Delete operations and migration/seeders executed with visible results |
| **L6: Error handling** | Clear failure mode if connection/SQL fails; `expect()` ensures test aborts on connect failure |

---

## 5. Stop Condition

**Three-engine evidence gap report complete.**

**Findings**:
- Across all 9 CI runs, **0** engines produced genuine integration evidence
- All three engines classified as **NOT VERIFIED**
- Container health checks passed in all 9 runs (L0 verified for all engines)
- **L1–L6** (connection through error handling) **NOT VERIFIED** for all engines
- **Root cause** of Run #4/5 step 6 failure classified **INCONCLUSIVE** — most likely MSVC `dlltool.exe` environment issue
- **P2-A**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34) — maintained

**No further agent action will be taken** without explicit owner authorization.

---
**Stop**: Three-engine evidence gap report complete. All engines NOT VERIFIED. Awaiting owner review.

---
**No production-readiness or P2-A acceptance claim is authorised.**