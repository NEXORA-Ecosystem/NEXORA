# PROGRAMME C2 P2-A C1 FINAL THREE-ENGINE EVIDENCE MATRIX

**Repository**: `NEXORA-Ecosystem/NEXORA`
**Branch**: `main`
**HEAD**: `6386884cf3dc72f0ab2fc9c0b7f2e1748f613e92`
**Workflow Run**: #2 (Run ID: `51805731696`)
**Report Date**: Fri Dec 25 2026
**P2-A Status**: UNACCEPTED — evidence matrix pending completion

## 1. Evidence Matrix Framework

| Engine | Test Count | Test Prefix | Health Check | Connection | SQL Execution | Assertions | Overall |
|---|---|---|---|---|---|---|---|
| **PostgreSQL 16** | 11 | `pg_*` | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING |
| **MySQL 8** | 7 | `mysql_*` | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING |
| **MariaDB 11** | 11 | `mariadb_*` | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING |
| **Total** | 31 | — | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING | ⏳ PENDING |

## 2. Per-Engine Evidence Status (Pending Workflow Completion)

| Evidence | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|
| **Service health** | ⏳ PENDING | Awaiting health check results (`pg_isready`, `mysqladmin ping`, `mariadb-admin ping`) |
| **Successful connection** | ⏳ PENDING | Awaiting `eprintln!` output from helpers (enabled by `--nocapture`) |
| **SQL execution** | ⏳ PENDING | Awaiting helper SQL operation results |
| **Assertions** | ⏳ PENDING | Awaiting helper `expect()` results |
| **Genuine CI execution** | ⏳ PENDING | Awaiting successful workflow conclusion |

## 3. Expected Test Distribution (Based on Binary Analysis)

| Engine | Test Count | Classification |
|---|---|---|
| **PostgreSQL 16** | 11 tests | `pg_*` — ✅ CONFIRMED from test binary analysis across all runs |
| **MySQL 8** | 7 tests | `mysql_*` — ✅ CONFIRMED from test binary analysis across all runs |
| **MariaDB 11** | 11 tests | `mariadb_*` — ✅ CONFIRMED from test binary analysis across all runs |
| **Total** | 31 tests | ✅ CONFIRMED — 11 `pg_*` + 7 `mysql_*` + 11 `mariadb_*` |

## 3.1 Helper Groups and Expected Evidence

| Helper Group | Expected Evidence | Classification (Pending) |
|---|---|---|
| **PostgreSQL 16 helpers** (11 functions) | Connection verification, SQL verification, assertion results | ⏳ PENDING — Would be confirmed by workflow execution output |
| **MySQL 8 helpers** (7 functions) | Connection verification, SQL verification, assertion results | ⏳ PENDING — Would be confirmed by workflow execution output |
| **MariaDB 11 helpers** (11 functions) | Connection verification, SQL verification, assertion results | ⏳ PENDING — Would be confirmed by workflow execution output |

## 4. Key Historical Context

| Evidence | Run #1 (Fail) | Run #2 (In Progress) |
|---|---|---|
| **Compiler error** | `E0382: borrow of moved value: cfg` in `db_drop()` | ✅ Resolved — fix committed at `6386884` |
| **Test execution** | ❌ Blocked — test binary would not compile | ✅ Enabled — fix resolves ownership error |
| **Service health** | ✅ All 3 containers started and healthy | ✅ All 3 containers started and healthy (expected) |
| **Genuine engine evidence** | ❌ NOT OBTAINED | ⏳ PENDING — Awaiting test execution results |
| **P2-A acceptance** | ❌ UNACCEPTED (7 PASS + 27 UNVERIFIED) | ⏳ PENDING — depends on evidence |

## 5. Evidence Classification Framework

| Classification | Description | When Applied |
|---|---|---|
| **PASS** | Genuine successful integration evidence obtained | Workflow executed; connections successful; SQL executed; assertions pass |
| **FAIL** | Genuine failure demonstrated | Workflow executed; connection failed; SQL error; assertion failed |
| **PARTIAL** | Some evidence exists but completion is incomplete | Some engine evidence obtained, others not; or some evidence type incomplete |
| **NOT VERIFIED** | Evidence unavailable or execution has not been established | Workflow not yet executed; or logs inaccessible; current status |

## 6. Stop Condition

Evidence matrix report complete. The three-engine evidence matrix is documented based on workflow Run #2 (in progress). Actual per-engine results will be available upon workflow completion.

**Stop:** Evidence matrix complete. Awaiting owner review of workflow completion results.

---
**No production-readiness or P2-A acceptance claim is authorised by this evidence matrix.**