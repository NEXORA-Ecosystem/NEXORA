# PROGRAMME C2 P2-A THREE-ENGINE EVIDENCE STATUS

**Repository**: `C:\xampp\htdocs\nxl`  
**Reported HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`  
**CI Runs Investigated**: #35, #36, #37, #38  
**Report Date**: Fri Dec 25 2026  
**Evidence Status**: All items NOT VERIFIED — genuine integration evidence not obtained

## 1. Overview

This status report records the evidence status for three-engine live database integration verification across PostgreSQL 16, MySQL 8, and MariaDB 11. All evidence items remain **NOT VERIFIED** because CI runs #35–#38 all failed before any engine could be exercised with genuine database operations.

## 2. Per-Engine Evidence Status

| Evidence | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|
| **Service health** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **Successful connection** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **SQL execution** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **Assertions** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **Genuine CI execution** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |

### Per-Run Status Summary

| Run | Commit | `--nocapture` | GNU Target | Engine Evidence |
|---|---|---|---|---|
| **#35** | `9664c62` (baseline) | ❌ No | N/A | ❌ NOT OBTAINED |
| **#36** | `11e3eea` (publication) | ❌ No | N/A | ❌ NOT OBTAINED |
| **#37** | `5be41c4` (--nocapture) | ✅ Yes | N/A | ❌ NOT OBTAINED |
| **#38** | `4e18cfc` (GNU target) | ✅ Yes | ✅ Attempted (Windows) | ❌ NOT OBTAINED |

## 3. Per-Engine Details

### PostgreSQL 16

| Item | Status | Rationale |
|---|---|---|
| **Service started** | ❓ Unknown | Cannot confirm without accessible logs (API 403) across any run |
| **Healthy** | ❓ Unknown | pg_isready result unavailable |
| **Connection succeeded** | ❓ Unknown | Helper `pg_open_then_close` not reached |
| **SQL executed** | ❓ Unknown | Test binary not reached |
| **Assertions passed** | ❓ Unknown | No evidence |
| **Genuine CI execution** | ❌ NOT OBTAINED | CI runs #35–#38 all failed |

### MySQL 8

| Item | Status | Rationale |
|---|---|---|
| **Service started** | ❓ Unknown | Cannot confirm without accessible logs (API 403) across any run |
| **Healthy** | ❓ Unknown | mysqladmin ping result unavailable |
| **Connection succeeded** | ❓ Unknown | Helper `mysql_open_then_close` not reached |
| **SQL executed** | ❓ Unknown | Test binary not reached |
| **Assertions passed** | ❓ Unknown | No evidence |
| **Genuine CI execution** | ❌ NOT OBTAINED | CI runs #35–#38 all failed |

### MariaDB 11

| Item | Status | Rationale |
|---|---|---|
| **Service started** | ❓ Unknown | Cannot confirm without accessible logs (API 403) across any run |
| **Healthy** | ❓ Unknown | mariadb-admin ping result unavailable |
| **Connection succeeded** | ❓ Unknown | Helper `mariadb_open_then_close` not reached |
| **SQL executed** | ❓ Unknown | Test binary not reached |
| **Assertions passed** | ❓ Unknown | No evidence |
| **Genuine CI execution** | ❌ NOT OBTAINED | CI runs #35–#38 all failed |

## 4. Test Helper Details (33 per-driver helpers)

| Helper Count | 33 total |
|---|---|
| **`expect()` failure semantics** | All 33 helpers use `expect()` patterns; failure behavior unchanged across all runs |
| **MariaDB port** | 3307 (changed from 3306 to avoid conflict with MySQL 8 port 3306) |
| **MySQL port** | 3306 |
| **PostgreSQL port** | 5432 |
| **`--nocapture` flag** | Added in commit `5be41c4` (run #37); enables `eprintln!` visibility when CI can execute, but CI cannot execute across any run |
| **GNU target workaround** | Added in commit `4e18cfc` (run #38); attempted to bypass `dlltool.exe` on Windows, but CI still failed |

## 5. Service Configuration (from workflow)

| Engine | Service Image | Port Mapping | Environment Variables |
|---|---|---|---|
| PostgreSQL 16 | `postgres:16` | 5432:5432 | `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` |
| MySQL 8 | `mysql:8` | 3306:3306 | `MYSQL_USER`, `MYSQL_PASSWORD`, `MYSQL_DB` |
| MariaDB 11 | `mariadb:11` | 3307:3306 | `MARIADB_USER`, `MARIADB_PASSWORD`, `MARIADB_DB` |

## 6. CI Run — Engine Evidence Matrix

| Run | Commit | `--nocapture` | GNU Target | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|---|---|---|
| **#35** | `9664c62` | ❌ No | N/A | ❌ NOT OBTAINED | ❌ NOT OBTAINED | ❌ NOT OBTAINED |
| **#36** | `11e3eea` | ❌ No | N/A | ❌ NOT OBTAINED | ❌ NOT OBTAINED | ❌ NOT OBTAINED |
| **#37** | `5be41c4` | ✅ Yes | N/A | ❌ NOT OBTAINED | ❌ NOT OBTAINED | ❌ NOT OBTAINED |
| **#38** | `4e18cfc` | ✅ Yes | ✅ Attempted | ❌ NOT OBTAINED | ❌ NOT OBTAINED | ❌ NOT OBTAINED |

## 7. Key Directives

1. **Do not attribute an Ubuntu failure to an MSVC issue without direct evidence.** The `ndb-server-integration` job runs on `ubuntu-latest`, which does not have the MSVC toolchain gap. However, the overall CI run conclusion of **failure** across all four runs may be driven by the separate `test` job's Windows leg, or by a different issue entirely.

2. **A green workflow alone is insufficient** if the database integration tests did not execute genuine database operations. This mandate is enforced by the acceptance criteria classification.

3. **All 27 acceptance criteria** classified as UNVERIFIED remain so because genuine integration evidence has not been obtained from any of the three engines across any of the four CI runs.

4. **P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

5. **Do not mark any engine PASS without genuine execution evidence.** All evidence items are NOT VERIFIED.

## 8. Evidence Classification

| Item | Classification | Rationale |
|---|---|---|
| Genuine CI execution (PG) | ❌ NOT VERIFIED | CI runs #35–#38 all failed |
| Genuine CI execution (MySQL) | ❌ NOT VERIFIED | CI runs #35–#38 all failed |
| Genuine CI execution (MariaDB) | ❌ NOT VERIFIED | CI runs #35–#38 all failed |
| Service health (PG) | ❓ NOT VERIFIED | Cannot confirm without logs |
| Service health (MySQL) | ❓ NOT VERIFIED | Cannot confirm without logs |
| Service health (MariaDB) | ❓ NOT VERIFIED | Cannot confirm without logs |
| Connection (PG) | ❓ NOT VERIFIED | Helper not reached |
| Connection (MySQL) | ❓ NOT VERIFIED | Helper not reached |
| Connection (MariaDB) | ❓ NOT VERIFIED | Helper not reached |
| SQL execution (PG) | ❌ NOT VERIFIED | Test binary not reached |
| SQL execution (MySQL) | ❌ NOT VERIFIED | Test binary not reached |
| SQL execution (MariaDB) | ❌ NOT VERIFIED | Test binary not reached |
| Assertions (PG) | ❌ NOT VERIFIED | No evidence |
| Assertions (MySQL) | ❌ NOT VERIFIED | No evidence |
| Assertions (MariaDB) | ❌ NOT VERIFIED | No evidence |

## 8. Stop Condition

This status report is complete. All three engines (PostgreSQL 16, MySQL 8, MariaDB 11) have **NOT VERIFIED** evidence status across CI runs #35–#38. Genuine integration evidence has not been obtained.

**No further agent action is required** unless the owner provides direction on the remediation path.

**P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

**No implementation, Git operations, or CI reruns have been performed** beyond what's documented. This report documents evidence status only, per the authorisation boundary.

---

**No production-readiness or P2-A acceptance claim is authorised by this report.**