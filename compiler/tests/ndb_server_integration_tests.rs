//! NDDB Server Integration Tests
//!
//! Integration suite for the `nxl_compiler::ndb` driver across PostgreSQL 16,
//! MySQL 8, MariaDB 11 and SQLite. All database work is executed through the
//! public NDDB API; see `compiler/tests/ndb_server_helpers/mod.rs`.
//!
//! # Execution policy (D6)
//!
//! There is no `with-server-tests` Cargo feature and `DB_AVAILABLE` is not
//! read by this suite. The 27 server tests skip unless
//! `NEXORA_RUN_SERVER_TESTS=1` is set, or `CI=true` with the required
//! `POSTGRES_USER/PASSWORD/DATABASE`, `MYSQL_USER/PASSWORD/DATABASE`, and
//! `MARIADB_USER/PASSWORD/DATABASE` variables. Service endpoints are
//! localhost:5432 (PostgreSQL 16), localhost:3306 (MySQL 8) and
//! localhost:3307 (MariaDB 11).
//!
//! The 4 SQLite/pool baseline tests need no external server and exercise
//! real NDDB SQLite and `ConnectionPool` operations.
//!
//! Compile-only verification (no database required):
//! `cargo test --target x86_64-pc-windows-gnu --test ndb_server_integration_tests --no-run`
//! Discovery: append `-- --list`.

use nxl_compiler::ndb::Driver;
mod ndb_server_helpers;

// ---------------------------------------------------------------------------
// Database Lifecycle
// ---------------------------------------------------------------------------

/// NDDB `Database::open_config` open/close/reopen with a verified probe query.
#[test]
fn pg_open_then_close() {
    crate::ndb_server_helpers::pg_open_then_close_helper(Driver::Postgres);
}

/// NDDB `Database::open_config` open/close/reopen with a verified probe query.
#[test]
fn mysql_open_then_close() {
    crate::ndb_server_helpers::mysql_open_then_close_helper(Driver::Mysql);
}

/// NDDB `Database::open_config` open/close/reopen against MariaDB 11 on port 3307.
#[test]
fn mariadb_open_then_close() {
    crate::ndb_server_helpers::mariadb_open_then_close_helper(Driver::MariaDb);
}

// ---------------------------------------------------------------------------
// CRUD Operations with Injection Resistance
// ---------------------------------------------------------------------------

/// NDDB parameterized binding of `' OR '1'='1` as data, plus expected errors.
#[test]
fn pg_crud_injection_resistance() {
    crate::ndb_server_helpers::pg_crud_injection_resistance_helper(Driver::Postgres);
}

/// NDDB parameterized binding of `' OR '1'='1` as data, plus expected errors.
#[test]
fn mysql_crud_injection_resistance() {
    crate::ndb_server_helpers::mysql_crud_injection_resistance_helper(Driver::Mysql);
}

/// NDDB parameterized binding of `' OR '1'='1` as data, plus expected errors.
#[test]
fn mariadb_crud_injection_resistance() {
    crate::ndb_server_helpers::mariadb_crud_injection_resistance_helper(Driver::MariaDb);
}

/// NDDB `query_rows`, `Query`, `first` and `count` with bound parameters.
#[test]
fn pg_select_with_params() {
    crate::ndb_server_helpers::pg_select_with_params_helper(Driver::Postgres);
}

/// NDDB `query_rows`, `Query`, `first` and `count` with bound parameters.
#[test]
fn mysql_select_with_params() {
    crate::ndb_server_helpers::mysql_select_with_params_helper(Driver::Mysql);
}

/// NDDB `query_rows`, `Query`, `first` and `count` with bound parameters.
#[test]
fn mariadb_select_with_params() {
    crate::ndb_server_helpers::mariadb_select_with_params_helper(Driver::MariaDb);
}

/// NDDB `insert`, `update`, `delete`, row assertions and UNIQUE error handling.
#[test]
fn pg_insert_update_delete() {
    crate::ndb_server_helpers::pg_insert_update_delete_helper(Driver::Postgres);
}

/// NDDB `insert`, `update`, `delete`, row assertions and UNIQUE error handling.
#[test]
fn mysql_insert_update_delete() {
    crate::ndb_server_helpers::mysql_insert_update_delete_helper(Driver::Mysql);
}

/// NDDB `insert`, `update`, `delete`, row assertions and UNIQUE error handling.
#[test]
fn mariadb_insert_update_delete() {
    crate::ndb_server_helpers::mariadb_insert_update_delete_helper(Driver::MariaDb);
}

// ---------------------------------------------------------------------------
// Migrations and Seeders
// ---------------------------------------------------------------------------

/// NDDB `migrate`/`rollback`/`refresh` and `run_seeders` with row assertions.
#[test]
fn pg_run_seeders() {
    crate::ndb_server_helpers::pg_run_seeders_helper(Driver::Postgres);
}

/// NDDB `migrate`/`rollback`/`refresh` and `run_seeders` with row assertions.
#[test]
fn mysql_run_seeders() {
    crate::ndb_server_helpers::mysql_run_seeders_helper(Driver::Mysql);
}

/// NDDB `migrate`/`rollback`/`refresh` and `run_seeders` with row assertions.
#[test]
fn mariadb_run_seeders() {
    crate::ndb_server_helpers::mariadb_run_seeders_helper(Driver::MariaDb);
}

/// NDDB `run_factory` generating 3 rows, asserted via `count`, plus error check.
#[test]
fn pg_run_factory() {
    crate::ndb_server_helpers::pg_run_factory_helper(Driver::Postgres);
}

/// NDDB `run_factory` generating 3 rows, asserted via `count`, plus error check.
#[test]
fn mysql_run_factory() {
    crate::ndb_server_helpers::mysql_run_factory_helper(Driver::Mysql);
}

/// NDDB `run_factory` generating 3 rows, asserted via `count`, plus error check.
#[test]
fn mariadb_run_factory() {
    crate::ndb_server_helpers::mariadb_run_factory_helper(Driver::MariaDb);
}

// ---------------------------------------------------------------------------
// Transactions
// ---------------------------------------------------------------------------

/// NDDB explicit `BEGIN`/`COMMIT`, `BEGIN`/`ROLLBACK`, error rollback and
/// post-completion verification on a fresh connection.
#[test]
fn pg_transaction_roundtrip() {
    crate::ndb_server_helpers::pg_transaction_roundtrip_helper(Driver::Postgres);
}

/// NDDB explicit `BEGIN`/`COMMIT`, `BEGIN`/`ROLLBACK`, error rollback and
/// post-completion verification on a fresh connection.
#[test]
fn mysql_transaction_roundtrip() {
    crate::ndb_server_helpers::mysql_transaction_roundtrip_helper(Driver::Mysql);
}

/// NDDB explicit `BEGIN`/`COMMIT`, `BEGIN`/`ROLLBACK`, error rollback and
/// post-completion verification on a fresh connection.
#[test]
fn mariadb_transaction_roundtrip() {
    crate::ndb_server_helpers::mariadb_transaction_roundtrip_helper(Driver::MariaDb);
}

/// NDDB SQLite `ndb::transaction` commit and rollback with row assertions.
#[test]
fn sqlite_transaction_roundtrip() {
    crate::ndb_server_helpers::sqlite_transaction_baseline();
}

// ---------------------------------------------------------------------------
// std.db Script Execution
// ---------------------------------------------------------------------------

/// NDDB `exec_multi` multi-statement script execution and error propagation.
#[test]
fn pg_std_db_script() {
    crate::ndb_server_helpers::pg_std_db_script_helper(Driver::Postgres);
}

/// NDDB `exec_multi` multi-statement script execution and error propagation.
#[test]
fn mysql_std_db_script() {
    crate::ndb_server_helpers::mysql_std_db_script_helper(Driver::Mysql);
}

/// NDDB `exec_multi` multi-statement script execution and error propagation.
#[test]
fn mariadb_std_db_script() {
    crate::ndb_server_helpers::mariadb_std_db_script_helper(Driver::MariaDb);
}

// ---------------------------------------------------------------------------
// Row Decoding (type conversion)
// ---------------------------------------------------------------------------

/// NDDB `query_rows`, `row_text`, `row_i64`, NULL decoding and conversion errors.
#[test]
fn pg_row_decoding_types() {
    crate::ndb_server_helpers::pg_row_decoding_types_helper(Driver::Postgres);
}

/// NDDB `query_rows`, `row_text`, `row_i64`, NULL decoding and conversion errors.
#[test]
fn mysql_row_decoding_types() {
    crate::ndb_server_helpers::mysql_row_decoding_types_helper(Driver::Mysql);
}

/// NDDB `query_rows`, `row_text`, `row_i64`, NULL decoding and conversion errors.
#[test]
fn mariadb_row_decoding_types() {
    crate::ndb_server_helpers::mariadb_row_decoding_types_helper(Driver::MariaDb);
}

// ---------------------------------------------------------------------------
// Pool and Concurrency (SQLite baseline + PostgreSQL 16 Criterion 9)
// ---------------------------------------------------------------------------

/// NDDB `ConnectionPool` sequential checkout, reuse and row assertions.
#[test]
fn pool_sequential_reuse() {
    crate::ndb_server_helpers::pool_sequential_reuse_baseline();
}

/// NDDB `ConnectionPool` concurrent capacity reservation (`max_size = 2`).
#[test]
fn pool_capacity_reservation_atomic() {
    crate::ndb_server_helpers::pool_capacity_reservation_atomic_test();
}

/// NDDB `ConnectionPool` release and reuse of a healthy connection.
#[test]
fn pool_health_check_on_release() {
    crate::ndb_server_helpers::pool_health_check_on_release_test();
}

/// PostgreSQL 16 `ConnectionPool` concurrency (Criterion 9): max_size=2,
/// 4 contended checkouts, no over-capacity, all connections returned/reusable.
#[test]
fn pg_pool_concurrency() {
    crate::ndb_server_helpers::pg_pool_concurrency_baseline();
}

// End of ndb_server_integration_tests.rs
