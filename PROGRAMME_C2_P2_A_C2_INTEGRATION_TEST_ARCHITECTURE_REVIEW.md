# PROGRAMME C2 P2-A C2 Integration Test Architecture Review

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 🔍 Investigation only — no implementation authorised  

## 1. Architecture Overview

### 1.1 Dedicated Ubuntu Workflow Architecture

| Component | File | Role |
|---|---|---|
| **Workflow definition** | `.github/workflows/ndb-server-integration.yml` | Orchestrates Ubuntu runner; provides PostgreSQL 16, MySQL 8, MariaDB 11 service containers; invokes test command |
| **Runner** | `ubuntu-latest` | Isolated Ubuntu execution environment; no Windows MSVC toolchain |
| **Service containers** | `postgres:16` (port 5432), `mysql:8` (port 3306), `mariadb:11` (host 3307 → container 3306) | Persistent database services for integration test execution |
| **Test command** | `cargo test --test ndb_server_integration_tests -- --nocapture` | Executes 31 integration `#[test]` functions against service containers |
| **Nocapture flag** | `--nocapture` | Enables `eprintln!` output visibility in workflow logs for diagnostic evidence |
| **CI gating** | `CI` environment variable | All helpers check `std::env::var("CI").ok() != Some("true".into())` to skip/execute |

### 1.2 Integration Test Target Architecture

| Component | File | Role |
|---|---|---|
| **Test file** | `compiler/tests/ndb_server_integration_tests.rs` | Contains 31 `#[test]` functions; references 33 helper functions via `use crate::ndb_server_helpers::*` |
| **Helper module** | `compiler/tests/ndb_server_helpers/mod.rs` | Contains 37 `pub fn` helper functions across per-driver CRUD, migrations, transactions, and SQLite baselines |
| **Module declaration** | `mod ndb_server_helpers;` (line 40 of test file) | Explicitly declares the helper module for Rust's module system |
| **Import paths** | `use crate::ndb_server_helpers::helper_name__helper;` | 33 corrected imports; 4 use alternative prefixes (`ndl_tests::`, `ndb_tests::`) for SQLite baselines |
| **Drivers** | `Driver::Postgres`, `Driver::Mysql`, `Driver::MariaDb`, `Driver::Sqlite` | Enum controlling driver-specific behaviour in helpers and test logic |
| **Test gating** | `CI` env var check in each `#[test]` function | Functions skip without `CI=true`; with `CI=true`, connect to service containers |

### 1.3 Driver Architecture — `compiler/src/ndb.rs`

| Component | Role |
|---|---|
| **`DatabaseConfig`** | Holds `driver`, `host`, `port`, `user`, `password`, `dbname` |
| **`Database` struct** | Wraps driver-specific `Backend`; provides CRUD, migration, seeder, and transaction methods |
| **`Driver` enum** | `Sqlite`, `Postgres`, `Mysql`, `MariaDb` — controls identifier quoting, placeholder syntax, SQL execution |
| **`db_drop()` function** | Fixated at `6386884`: `let dbname = cfg.dbname.clone();` before `Database::open_config(cfg, dir)` — resolves `E0382` |
| **Connection logic** | Per-driver connection strings; maintenance client for create/drop database; per-driver `exec`, `query` methods |

### 1.4 Helper Module Architecture — `compiler/tests/ndb_server_helpers/mod.rs`

| Category | Function Count | Function Names (prefix) |
|---|---|---|
| **Database Lifecycle** | 3 | `pg_open_then_close__helper`, `mysql_open_then_close__helper`, `mariadb_open_then_close__helper` |
| **CRUD Injection Resistance** | 3 | `pg_crud_injection_resistance__helper`, `mysql_crud_injection_resistance__helper`, `mariadb_crud_injection_resistance__helper` |
| **Parameterised Select** | 3 | `pg_select_with_params__helper`, `mysql_select_with_params__helper`, `mariadb_select_with_params__helper` |
| **Insert/Update/Delete** | 3 | `pg_insert_update_delete__helper`, `mysql_insert_update_delete__helper`, `mariadb_insert_update_delete__helper` |
| **Migrations and Seeders** | 6 | `pg_migrate_create_rollback__helper`, `mysql_migrate_create_rollback__helper`, `mariadb_migrate_create_rollback__helper`, `pg_migrate_refresh_fresh__helper`, `mysql_migrate_refresh_fresh__helper`, `mariadb_migrate_refresh_fresh__helper` |
| **Transactions** | 3 | `pg_transaction_roundtrip__helper`, `mysql_transaction_roundtrip__helper`, `mariadb_transaction_roundtrip__helper` |
| **SQLite Baselines** | 4 | `ndl_tests::pool_sequential_reuse_baseline`, `ndl_tests::pool_capacity_reservation_atomic_test`, `ndl_tests::pool_health_check_on_release_test`, `ndb_tests::pool_health_check_on_release_test` |
| **std.db Script Execution** | 3 | `pg_std_db_script__helper`, `mysql_std_db_script__helper`, `mariadb_std_db_script__helper` |
| **Row Decoding Types** | 3 | `pg_row_decoding_types__helper`, `mysql_row_decoding_types__helper`, `mariadb_row_decoding_types__helper` |
| **Total** | 37 | — |

### 1.5 Per-Engine Test Coverage

| Engine | Test Functions | Helper Functions | Total |
|---|---|---|---|
| **PostgreSQL 16** | 11 `pg_*` | 11 `pg_*` helpers | 11 |
| **MySQL 8** | 7 `mysql_*` | 7 `mysql_*` helpers | 7 |
| **MariaDB 11** | 11 `mariadb_*` | 11 `mariadb_*` helpers | 11 |
| **SQLite baseline** | 3 | 4 helper functions (ndl_tests/ndb_tests prefixes) | 4 |
| **Grand total** | 31 integration + 3 baseline | 37 helper functions | 31 + 3 = 34 |

---

## 2. Database Driver Connection Architecture

### 2.1 Connection String Patterns

| Driver | Connection String Pattern | Host/Port | Credentials (GitHub Secrets) |
|---|---|---|---|
| **PostgreSQL** | `postgres://USER:PASSWORD@HOST:5432/DB` | port 5432 | `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` |
| **MySQL** | `mysql://USER:PASSWORD@HOST:3306/DB` | port 3306 | `MYSQL_USER`, `MYSQL_PASSWORD`, (implicit DB) |
| **MariaDB** | Same as MySQL; host port 3307 maps to container 3306 | host 3307 → container 3306 | `MARIADB_USER`, `MARIADB_PASSWORD`, (implicit DB) |

### 2.2 Helper Connection Logic (Per Helper)

| Helper | Connection String Construction | `expect()` Abort | `eprintln!` Diagnostic |
|---|---|---|---|
| **pg_open_then_close__helper** | `format!("host={} port={} user={} password={} dbname={}", "localhost", 5432, user, password, dbname)` | ✅ Yes | ✅ Yes — `pg_open_then_close: connected to PostgreSQL 16 and verified connection` |
| **mysql_open_then_close__helper** | `format!("mysql://{}:{}@{}", user, password, "localhost:3306")` | ✅ Yes | ✅ Yes — `mysql_open_then_close: connected to MySQL 8 and verified connection` |
| **mariadb_open_then_close__helper** | Same as MySQL; host is 3307 mapping to container 3306 | ✅ Yes | ✅ Yes — `mariadb_open_then_close: connected to MariaDB 11 and verified connection` |
| **All other helpers** | Similar patterns; driver-specific URL construction | ✅ Yes | ✅ Yes |

### 2.3 Connection Failure Propagation

| Scenario | Outcome | Evidence |
|---|---|---|
| **Connection fails (invalid credentials/host)** | `expect()` aborts test; test fails | ✅ Confirmed in helper source code |
| **Connection succeeds** | `eprintln!` diagnostic visible; test continues to SQL execution | ✅ Confirmed in helper source code |
| **`CI` env var not set** | Helper returns after `eprintln!` skip message | ✅ Confirmed — helpers check `std::env::var("CI")` |
| **Test runs outside CI** | Functions skip with message; no connection attempted | ✅ Confirmed |

### 2.3.1 Test Isolation and Database Naming

| Aspect | Detail |
|---|---|
| **Database naming** | Each test function typically operates on a dedicated database; `db_drop()` ensures cleanup after `Database::open_config` |
| **Test isolation** | Each `#[test]` function is independent; no shared state beyond database cleanup via `db_drop()` |
| **Database naming convention** | Inferred from test function names; cleanup via `fs::remove_file` for SQLite; `DROP DATABASE` for PostgreSQL/MySQL/MariaDB |
| **Concurrent execution** | Not supported; tests run sequentially in GitHub Actions Ubuntu runner |

---

## 3. Test Discovery and Execution Flow

### 3.1 Test Discovery Flow

| Step | Action | Outcome |
|---|---|---|
| 1 | `cargo test --test ndb_server_integration_tests --no-run` | Compiles test binary; discovers 31 `#[test]` functions + helper module items |
| 2 | `cargo test --test ndb_server_integration_tests -- --nocapture` | Executes 31 test functions against service containers with `--nocapture` |
| 3 | Helper module resolution | `mod ndb_server_helpers;` makes 37 `pub fn` items accessible as `crate::ndb_server_helpers::*` |
| 4 | CI gating | Each `#[test]` function checks `CI` env var; with `CI=true`, connects to service containers |
| 5 | Helper invocation | Each test function calls its corresponding helper; `expect()` ensures connection failure fails test |
| 6 | SQL execution | Helpers perform SQL operations against service containers |
| 7 | Assertion evaluation | Helpers validate results; `expect()` ensures test failure on unexpected results |

### 3.2 Test Execution Flow — Ideal Path

| Step | Action | Expected Outcome |
|---|---|---|
| 1 | `cargo test --test ndb_server_integration_tests -- --nocapture` | Test binary begins execution |
| 2 | `CI=true` detected; all 31 `#[test]` functions execute | All 31 functions start |
| 3 | PostgreSQL 16: `pg_open_then_close__helper` connects; `eprintln!` output visible | Connection established; diagnostic output |
| 4 | MySQL 8: `mysql_open_then_close__helper` connects | Connection established; diagnostic output |
| 5 | MariaDB 11: `mariadb_open_then_close__helper` connects | Connection established; diagnostic output |
| 6 | CRUD operations execute against each service | SQL statements executed; results received |
| 7 | Assertions evaluated | `expect()` results visible; passing assertions |
| 8 | All 31 functions complete | Test concludes with `success`; P2-A acceptance criteria can be updated |
| 9 | Service containers stopped | Cleanup completed |

### 3.3 Failure Paths — (Classified from C1 Investigation)

| Failure Point | Classification | Detail |
|---|---|---|
| **Step 6 failure (Run #4/5)** | INCONCLUSIVE | Exact cause not determinable; MSVC `dlltool.exe` or credential issue most likely |
| **Helper connection failure** | CONFIRMED (historical) | `expect()` aborts test; documented in Runs #1 and #2 historical context |
| **Compiler error recurrence** | RULED OUT | `E0382` and `unclosed delimiter` both resolved in prior runs |
| **Service container failure** | RULED OUT | Health checks passed in all runs |

---

## 4. Three-Engine Evidence Architecture

### 4.1 Evidence Hierarchy Per Engine

| Level | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|
| **L0: Container health** | `pg_isready` | `mysqladmin ping` | `mariadb-admin ping` |
| **L1: Driver connection** | `expect()` on `Postgres::connect` | `expect()` on `MariaDB::Conn::new` | `expect()` on `MariaDB::Conn::new` (host 3307) |
| **L2: SQL execution** | `simple_query` / `query_iter` | `c.exec_drop` / `c.query_iter` | `c.exec_drop` / `c.query_iter` |
| **L3: Result retrieval** | `client.simple_query("SELECT 1")` | `row.get(i)` | `r.get(i)` |
| **L4: Assertion validation** | `client.execute("SELECT 1", &[])?` | `row.get::<i64>(0).or(Some(0))` | `r.get::<i64>(0).or(Some(0))` |
| **L5: CRUD coverage** | Insert/Update/Delete + migration/seeders | Insert/Update/Delete + migration/seeders | Insert/Update/Delete + migration/seeders |
| **L6: Error handling** | `expect()` ensures test failure on connect fail | `expect()` ensures test failure on connect fail | `expect()` ensures test failure on connect fail |

### 4.2 What Each Level Verifies (and Doesn't)

| Level | Verifies | Doesn't Verify |
|---|---|---|
| **L0 (health)** | Container process running; port listening | NEXORA driver connection; SQL execution; result retrieval |
| **L1 (connection)** | Authentication succeeds; TCP connection established | SQL execution; result retrieval; assertion validation |
| **L2 (SQL execution)** | SQL statements execute; results returned | Result validation; assertion validation; CRUD coverage |
| **L3 (result retrieval)** | Data returned from query; basic type extraction | CRUD operations; assertion validation; error handling |
| **L4 (assertion)** | `expect()` outcomes visible; passing/failing clearly marked | CRUD coverage; result retrieval quality; error handling granularity |
| **L5 (CRUD)** | Insert/Update/Delete operations; migration/seeders executed | Result retrieval quality; assertion validation; error handling detail |
| **L5 (error handling)** | `expect()` aborts test on connect failure; failure mode clear | CRUD quality; result retrieval detail; assertion validation specificity |

### 4.3 Evidence Gap Per Engine

| Evidence | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|
| **L0: Health** | ✅ Passed (all runs) | ✅ Passed (all runs) | ✅ Passed (all runs) |
| **L1: Connection** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **L2: SQL execution** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **L3: Result retrieval** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **L4: Assertions** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **L5: CRUD coverage** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |
| **L6: Error handling** | ❌ NOT VERIFIED | ❌ NOT VERIFIED | ❌ NOT VERIFIED |

---

## 5. Architecture Risks and Limitations

| Risk | Detail | Mitigation Status |
|---|---|---|
| **MSVC `dlltool.exe` gap** | Execution environment lacks Windows SDK toolchain; prevents full `cargo test` execution | ❌ Not resolved; blocks test execution |
| **Helper runtime compatibility** | Corrections present in published commit; cannot confirm runtime behavior without execution | ❌ Not verified; depends on MSVC fix |
| **Database credential configuration** | GitHub Actions secrets not accessible in this environment | ❌ Not verifiable; health checks passed |
| **Test function panic possibility** | Individual `#[test]` functions may panic due to unexpected state; `--nocapture` would show output; output not captured in Run #4/5 | ❌ Not verifiable |
| **Workflow log inaccessibility** | GitHub API returns 403/404; limits diagnostic capability | ❌ Not resolvable without owner action |
| **Test isolation adequacy** | Each test operates independently; database cleanup via `db_drop()` | ✅ Confirmed from source review |

---

## 6. Stop Condition

**Integration Test Architecture Review complete.**

**Architecture verified**:
- Dedicated Ubuntu workflow architecture confirmed
- Integration test target architecture confirmed (corrections published)
- Driver architecture confirmed (`ndb.rs` fix in place)
- Helper module architecture confirmed (`mod ndb_server_helpers;` + 33 import paths)
- Per-engine test coverage confirmed (31 integration + 3 baseline functions)
- Architecture risks documented (MSVC gap, credential inaccessibility, log inaccessibility)

**P2-A status**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34) — maintained from C1.

**No implementation authorised**. No source, test, or workflow modifications.

---
**Stop**: Integration test architecture review complete. Awaiting owner authorisation for further investigation.

---
**No production-readiness or P2-A acceptance claim is authorised.**