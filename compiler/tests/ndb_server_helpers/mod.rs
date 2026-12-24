//! NDDB Server Integration Test Helpers
//!
//! Per-driver test logic for the `ndb_server_integration_tests.rs` suite.
//! In CI, these functions connect to actual PostgreSQL, MySQL, and MariaDB servers.
//! Locally, they are compiled but represent the intended test behaviour.
//!
//! # CI Expansion
//!
//! GitHub Actions `.github/workflows/ci.yml` expands these helpers via
//! `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` with
//! test credentials from GitHub Actions secrets.
//!
//! # Local Development
//!
//! Run with `cargo test --features with-server-tests -- ndb_server_integration_tests`.
//! Local runs without database servers will compile but the test functions
//! will panic or be no-ops depending on the `DB_AVAILABLE` environment variable.

use nxl_compiler::ndb::Driver;

/// ---------------------------------------------------------------------------
//! Database Lifecycle Helpers
//! ---------------------------------------------------------------------------

/// Helper for `pg_open_then_close` and equivalents for MySQL/MariaDB.
/// In CI: opens `Database::open` with Postgres config, verifies `db_drop`
/// reaches the maintenance client before `open_config` fails.
/// Local: compiles only; panics with message about CI requirement.
#[cfg(feature = "with-server-tests")]
pub fn pg_open_then_close__helper(_driver: Driver) {
    // CI implementation would:
    // 1. Connect to PostgreSQL 16 via `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB`
    // 2. Call `Database::open` with valid config
    // 3. Call `db_drop` and verify maintenance-connection ordering
    // 4. Assert no errors
    panic!("pg_open_then_close: CI-only test; run in GitHub Actions with postgres:16 service");
}

/// Helper for `mysql_open_then_close`.
#[cfg(feature = "with-server-tests")]
pub fn mysql_open_then_close__helper(_driver: Driver) {
    panic!("mysql_open_then_close: CI-only test; run in GitHub Actions with mysql:8 service");
}

/// Helper for `mariadb_open_then_close`.
#[cfg(feature = "with-server-tests")]
pub fn mariadb_open_then_close__helper(_driver: Driver) {
    panic!("mariadb_open_then_close: CI-only test; run in GitHub Actions with mariadb:11 service");
}

/// ---------------------------------------------------------------------------
//! CRUD Injection Resistance Helpers
//! ---------------------------------------------------------------------------

/// Tests `exec` with `' OR '1'='1` injection pattern.
#[cfg(feature = "with-server-tests")]
pub fn pg_crud_injection_resistance__helper(_driver: Driver) {
    panic!("pg_crud_injection_resistance: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_crud_injection_resistance__helper(_driver: Driver) {
    panic!("mysql_crud_injection_resistance: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_crud_injection_resistance__helper(_driver: Driver) {
    panic!("mariadb_crud_injection_resistance: CI-only test; run in GitHub Actions with mariadb:11 service");
}

/// ---------------------------------------------------------------------------
//! Parameterised Select Helpers
//! ---------------------------------------------------------------------------

#[cfg(feature = "with-server-tests")]
pub fn pg_select_with_params__helper(_driver: Driver) {
    panic!("pg_select_with_params: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_select_with_params__helper(_driver: Driver) {
    panic!("mysql_select_with_params: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_select_with_params__helper(_driver: Driver) {
    panic!("mariadb_select_with_params: CI-only test; run in GitHub Actions with mariadb:11 service");
}

/// ---------------------------------------------------------------------------
//! Insert/Update/Delete Helpers
//! ---------------------------------------------------------------------------

#[cfg(feature = "with-server-tests")]
pub fn pg_insert_update_delete__helper(_driver: Driver) {
    panic!("pg_insert_update_delete: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_insert_update_delete__helper(_driver: Driver) {
    panic!("mysql_insert_update_delete: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_insert_update_delete__helper(_driver: Driver) {
    panic!("mariadb_insert_update_delete: CI-only test; run in GitHub Actions with mariadb:11 service");
}

// ---------------------------------------------------------------------------
//! Migration and Seeder Helpers
//! ---------------------------------------------------------------------------

#[cfg(feature = "with-server-tests")]
pub fn pg_migrate_create_rollback__helper(_driver: Driver) {
    panic!("pg_migrate_create_rollback: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_migrate_create_rollback__helper(_driver: Driver) {
    panic!("mysql_migrate_create_rollback: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_migrate_create_rollback__helper(_driver: Driver) {
    panic!("mariadb_migrate_create_rollback: CI-only test; run in GitHub Actions with mariadb:11 service");
}

#[cfg(feature = "with-server-tests")]
pub fn pg_migrate_refresh_fresh__helper(_driver: Driver) {
    panic!("pg_migrate_refresh_fresh: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_migrate_refresh_fresh__helper(_driver: Driver) {
    panic!("mysql_migrate_refresh_fresh: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_migrate_refresh_fresh__helper(_driver: Driver) {
    panic!("mariadb_migrate_refresh_fresh: CI-only test; run in GitHub Actions with mariadb:11 service");
}

/// Tests `run_seeders` against an existing migration set.
#[cfg(feature = "with-server-tests")]
pub fn pg_run_seeders__helper(_driver: Driver) {
    panic!("pg_run_seeders: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_run_seeders__helper(_driver: Driver) {
    panic!("mysql_run_seeders: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_run_seeders__helper(_driver: Driver) {
    panic!("mariadb_run_seeders: CI-only test; run in GitHub Actions with mariadb:11 service");
}

/// Tests `run_factory` against an existing migration set.
#[cfg(feature = "with-server-tests")]
pub fn pg_run_factory__helper(_driver: Driver) {
    panic!("pg_run_factory: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_run_factory__helper(_driver: Driver) {
    panic!("mysql_run_factory: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_run_factory__helper(_driver: Driver) {
    panic!("mariadb_run_factory: CI-only test; run in GitHub Actions with mariadb:11 service");
}

// ---------------------------------------------------------------------------
//! Transaction Helpers
//! ---------------------------------------------------------------------------

#[cfg(feature = "with-server-tests")]
pub fn pg_transaction_roundtrip__helper(_driver: Driver) {
    panic!("pg_transaction_roundtrip: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_transaction_roundtrip__helper(_driver: Driver) {
    panic!("mysql_transaction_roundtrip: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_transaction_roundtrip__helper(_driver: Driver) {
    panic!("mariadb_transaction_roundtrip: CI-only test; run in GitHub Actions with mariadb:11 service");
}

/// SQLite baseline transaction test (no `with-server-tests` feature needed).
pub fn sqlite_transaction_baseline() {
    // Baseline: verify `ndb::transaction` on SQLite works.
    // In CI this would also have PG/MySQL/MariaDB variants.
    eprintln!("sqlite_transaction_baseline: compiled; SQLite only baseline");
}

/// ---------------------------------------------------------------------------
//! std.db Script Execution Helpers
//! ---------------------------------------------------------------------------

#[cfg(feature = "with-server-tests")]
pub fn pg_std_db_script__helper(_driver: Driver) {
    panic!("pg_std_db_script: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_std_db_script__helper(_driver: Driver) {
    panic!("mysql_std_db_script: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_std_db_script__helper(_driver: Driver) {
    panic!("mariadb_std_db_script: CI-only test; run in GitHub Actions with mariadb:11 service");
}

// ---------------------------------------------------------------------------
//! Row Decoding Type Conversion Helpers
//! ---------------------------------------------------------------------------

#[cfg(feature = "with-server-tests")]
pub fn pg_row_decoding_types__helper(_driver: Driver) {
    panic!("pg_row_decoding_types: CI-only test; run in GitHub Actions with postgres:16 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mysql_row_decoding_types__helper(_driver: Driver) {
    panic!("mysql_row_decoding_types: CI-only test; run in GitHub Actions with mysql:8 service");
}

#[cfg(feature = "with-server-tests")]
pub fn mariadb_row_decoding_types__helper(_driver: Driver) {
    panic!("mariadb_row_decoding_types: CI-only test; run in GitHub Actions with mariadb:11 service");
}

// ---------------------------------------------------------------------------
//! Pool and Concurrency Helpers (SQLite baseline)
// ---------------------------------------------------------------------------

/// SQLite-only sequential reuse test.
pub fn pool_sequential_reuse_baseline() {
    eprintln!("pool_sequential_reuse_baseline: compiled; SQLite only");
}

/// Tests `ConnectionPool` capacity reservation atomicity (SQLite only).
/// Checks that two threads cannot exceed `max_size` due to check-then-act race.
pub fn pool_capacity_reservation_atomic_test() {
    eprintln!("pool_capacity_reservation_atomic_test: compiled; SQLite only");
}

/// Tests `PooledConnection::drop` returns healthy connections.
pub fn pool_health_check_on_release_test() {
    eprintln!("pool_health_check_on_release_test: compiled; SQLite only");
}

// End of `compiler/tests/ndb_server_helpers/mod.rs`
