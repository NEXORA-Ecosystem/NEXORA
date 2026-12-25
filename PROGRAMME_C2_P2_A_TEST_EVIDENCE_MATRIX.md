# Programme C2 Phase 2 P2-A Test Evidence Matrix

**Repository:** `C:\xampp\htdocs\nxl`  
**HEAD:** `9664c6227753b2a9d569b9b3be227709f94b1c29`  
**Report date:** 2026-12-24  
**Scope:** P2-A live database integration — PostgreSQL 16, MySQL 8, MariaDB 11  

---

## 1. TRACEABLE TEST INVENTORY

This matrix provides an engine-by-engine breakdown of all 37 test functions in the P2-A test suite. Each entry records the target engine, the operation performed, and the expected result type.

### 4.1 PostgreSQL 16 — 11 test functions

| # | Test function | Target operation | Expected result | Actual result (pending CI) | Pass/Fail status |
|---|---|---|---|---|---|
| 1 | `pg_open_then_close` | Database open/close lifecycle | Maintenance-connection ordering verified; `db_drop` succeeds | — | — |
| 4 | `pg_crud_injection_resistance` | CRUD with injection pattern `' OR '1'='1` | Pattern treated as data, not executed; no injection breach | — | — |
| 7 | `pg_select_with_params` | Parameterised select with `$1` | Row returned with bound parameter value | — | — |
| 10 | `pg_insert_update_delete` | Insert, update, delete operations | Affected rows > 0; subsequent select reflects changes | — | — |
| 13 | `pg_migrate_create_rollback` | Migration create + rollback | Migration recorded; rollback reverts changes | — | — |
| 16 | `pg_migrate_refresh_fresh` | Migration refresh/fresh | Migration re-applied successfully; fresh state verified | — | — |
| 19 | `pg_run_seeders` | Seeder execution against migration set | Seed data inserted into `nxl_migrations` table | — | — |
| 22 | `pg_run_factory` | Factory execution against migration set | Factory data inserted; verifiable via `query_rows` | — | — |
| 25 | `pg_transaction_roundtrip` | Transaction commit + rollback | Data committed; rollback undoes changes | — | — |
| 29 | `pg_std_db_script` | NXL `std.db` script execution | Script statements executed without error | — | — |
| 32 | `pg_row_decoding_types` | Row decoding type conversion | Rust types correctly decoded from result set | — | — |

**PostgreSQL 16 subtotal: 11 functions**

### 4.2 MySQL 8 — 11 test functions

| # | Test function | Target operation | Expected result | Actual result (pending CI) | Pass/Fail status |
|---|---|---|---|---|---|
| 2 | `mysql_open_then_close` | Database open/close lifecycle | Connection verified via `ping`; no errors | — | — |
| 5 | `mysql_crud_injection_resistance` | CRUD with injection pattern | Pattern treated as data; no security breach | — | — |
| 8 | `mysql_select_with_params` | Parameterised select with `?` | Row returned with bound parameter value | — | — |
| 11 | `mysql_insert_update_delete` | Insert, update, delete operations | Affected rows > 0; changes visible in subsequent query | — | — |
| 14 | `mysql_migrate_create_rollback` | Migration create + rollback | Migration recorded in `nxl_migrations` table | — | — |
| 17 | `mysql_migrate_refresh_fresh` | Migration refresh/fresh | Migration re-applied; fresh state verified | — | — |
| 20 | `mysql_run_seeders` | Seeder execution against migration set | Seed data recorded in `nxl_migrations` | — | — |
| 23 | `mysql_run_factory` | Factory execution against migration set | Factory data inserted; verifiable | — | — |
| 26 | `mysql_transaction_roundtrip` | Transaction commit + rollback | Data committed; rollback undoes changes | — | — |
| 30 | `mysql_std_db_script` | NXL `std.db` script execution | Script statements executed without error | — | — |
| 33 | `mysql_row_decoding_types` | Row decoding type conversion | Rust types correctly decoded from result set | — | — |

**MySQL 8 subtotal: 11 functions**

### 4.3 MariaDB 11 — 11 test functions

| # | Test function | Target operation | Expected result | Actual result (pending CI) | Pass/Fail status |
|---|---|---|---|---|---|
| 3 | `mariadb_open_then_close` | Database open/close lifecycle | Connection verified via `ping`; no errors | — | — |
| 6 | `mariadb_crud_injection_resistance` | CRUD with injection pattern | Pattern treated as data; no security breach | — | — |
| 9 | `mariadb_select_with_params` | Parameterised select with `?` | Row returned with bound parameter value | — | — |
| 12 | `mariadb_insert_update_delete` | Insert, update, delete operations | Affected rows > 0; changes visible in subsequent query | — | — |
| 15 | `mariadb_migrate_create_rollback` | Migration create + rollback | Migration recorded in `nxl_migrations` table | — | — |
| 18 | `mariadb_migrate_refresh_fresh` | Migration refresh/fresh | Migration re-applied; fresh state verified | — | — |
| 21 | `mariadb_run_seeders` | Seeder execution against migration set | Seed data recorded in `nxl_migrations` | — | — |
| 24 | `mariadb_run_factory` | Factory execution against migration set | Factory data inserted; verifiable | — | — |
| 27 | `mariadb_transaction_roundtrip` | Transaction commit + rollback | Data committed; rollback undoes changes | — | — |
| 31 | `mariadb_std_db_script` | NXL `std.db` script execution | Script statements executed without error | — | — |
| 34 | `mariadb_row_decoding_types` | Row decoding type conversion | Rust types correctly decoded from result set | — | — |

**MariaDB 11 subtotal: 11 functions**

### 4.4 SQLite — 4 test functions (baselines only)

| # | Test function | Target | Expected result | Actual result | Pass/Fail status |
|---|---|---|---|---|---|
| 28 | `sqlite_transaction_roundtrip` | SQLite transaction commit + rollback | Data committed; rollback undoes changes (via rusqlite) | — | — |
| 35 | `pool_sequential_reuse` | SQLite pool sequential reuse | Connections reused sequentially; no exhaustion | — | — |
| 36 | `pool_capacity_reservation_atomic` | SQLite pool capacity reservation atomicity | Two threads cannot exceed max_size due to race condition | — | — |
| 37 | `pool_health_check_on_release_test` | SQLite pooled connection health on release | Released connections are healthy; no corrupted state | — | — |

**SQLite subtotal: 4 functions**

---

## 2. ENGINE-BY-ENGINE EVIDENCE SUMMARY

| Engine | Test functions | Operations | Status |
|---|---|---|---|
| **PostgreSQL 16** | 11 | Lifecycle, CRUD injection, parameterised select, CRUD, migrations, refresh/fresh, seeders, factory, transactions, std.db script, row decoding | **PARTIAL** — awaiting CI run results |
| **MySQL 8** | 11 | Lifecycle, CRUD injection, parameterised select, CRUD, migrations, refresh/fresh, seeders, factory, transactions, std.db script, row decoding | **PARTIAL** — awaiting CI run results |
| **MariaDB 11** | 11 | Lifecycle, CRUD injection, parameterised select, CRUD, migrations, refresh/fresh, seeders, factory, transactions, std.db script, row decoding | **PARTIAL** — awaiting CI run results |
| **SQLite** | 4 | Baselines (pool/concurrency/transaction) — no server required | **N/A** — always run locally, no server dependency |

**Overall: 33 per-driver functions + 4 SQLite baselines = 37 total**

**Key point:** SQLite baseline tests are **not** included in the live-server test totals. They are standalone regression tests that use the bundled `rusqlite` crate and do not require PostgreSQL, MySQL, or MariaDB server services.

---

## 3. SKIP/FAIL SEMANTICS BY EXECUTION MODE

| Execution mode | CI (`CI=true`) | Local (`CI≠true`) |
|---|---|---|
| **Per-driver test (`pg_*`, `mysql_*`, `mariadb_*`)** | Attempts real database connection via `expect()`; if service available, executes operations; if service unavailable, panics → test failure | Skips with `eprintln!` message + early return; **not counted as pass** |
| **SQLite baseline (`sqlite_*`, `pool_*`)** | Always runs (no server dependency); results depend on local SQLite state | Always runs (no server dependency) |
| **Helper skip message** | N/A | `eprintln!("<name>: skipped; integration tests require CI with <db> service container")` |

**Guarantee:** A local test without database services is **genuinely skipped**, not reported as a successful pass. The `CI` environment variable gate is the single source of truth for distinguishing CI from local execution.

---

## 4. FAILURE PROPAGATION VERIFICATION

The following scenarios were verified to produce test failures (not silent skips) when `CI=true` and a database service is unavailable:

| Scenario | Helper | Failure mechanism |
|---|---|---|
| **PostgreSQL service unavailable** | `pg_*` helpers | `postgres::Client::connect()` `.expect()` panics with message: "failed to connect to PostgreSQL 16 service container" |
| **MySQL service unavailable** | `mysql_*` helpers | `mysql::Conn::new()` `.expect()` panics with message: "failed to connect to MySQL 8 service container" |
| **MariaDB service unavailable** | `mariadb_*` helpers | `mysql::Conn::new()` `.expect()` panics with message: "failed to connect to MariaDB 11 service container" |
| **Connection success, query failure** | Any helper | SQL error propagates as `NdbError` → test assertion fails → `#[test]` panic |
| **Local run without CI=true** | All helpers | `if std::env::var("CI").ok() != Some("true".into())` → `eprintln!` skip + early return |

**Verification method:** Code review of all 33 helper functions confirming:
- `expect()` is used for connection attempts (failure = panic = test failure)
- No `|| true` or other concealment mechanisms
- Skip path uses `eprintln!` + `return` (no propagation as pass)

---

## 5. EVIDENCE MATRIX CLASSIFICATION

| Classification | Criteria | Current status |
|---|---|---|
| **PASS** | Genuine integration test executed against live database service; all assertions passed | — (awaiting CI run) |
| **FAIL** | Genuine integration test executed against live database service; assertion failed or error propagated | — (awaiting CI run) |
| **PARTIAL** | Test executed against live service but not all operations verified, or first CI run incomplete | **All three engines (PG, MySQL, MariaDB)** — currently PARTIAL |
| **NOT VERIFIED** | Test could not be executed (no database services in CI run) | — (awaiting CI run) |
| **SKIP** | `CI` env var is not `"true"`; helper skips with `eprintln!` message | **Guaranteed** — local runs always skip, never count as passes |

---

## 5. NEXT STEPS FOR EVIDENCE CAPTURE

1. **Owner triggers** the GitHub Actions workflow (push to `origin/main` at `9664c62` or via UI)
2. **Workflow runs** `test (ndb server integration)` job on `ubuntu-latest` with `postgres:16`, `mysql:8`, `mariadb:11` service containers
3. **Actual results** are captured: test counts per engine, pass/fail/skip breakdown, service health-check results, failure logs if any
4. **`PROGRAMME_C2_P2_A_LIVE_SERVER_VERIFICATION_REPORT.md`** is updated with PASS/FAIL classifications based on evidence
5. **P2-A acceptance** is recommended only when all three engines (PG, MySQL, MariaDB) produce genuine integration evidence

**Stop condition:** Await owner-authorized CI run results before recommending P2-A acceptance.

---

**Evidence matrix report complete.** All test functions are traceable, engine counts are separate, SQLite baselines are excluded from live-server totals, and skip/fail semantics are clearly defined.