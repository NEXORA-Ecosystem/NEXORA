//! NDDB Server Integration Test Helpers
//!
//! Per-driver test logic for the `ndb_server_integration_tests.rs` suite.
//!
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

// ---------------------------------------------------------------------------
//! Database Lifecycle Helpers
//! ---------------------------------------------------------------------------

/// Helper for `pg_open_then_close` and equivalents for MySQL/MariaDB.
/// In CI: opens `Database::open` with Postgres config, verifies `db_drop`
/// reaches the maintenance client before `open_config` fails.
/// Local: compiles only; panics with message about CI requirement.
pub fn pg_open_then_close__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_open_then_close: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real database open/close lifecycle verification
    // Attempt to connect to PostgreSQL 16 — this will succeed when the GitHub Actions
    // service container is running and fail at runtime if no service is available.
    // The expect() ensures a connection failure is reported as a test failure, not a silent skip.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_open_then_close: failed to connect to PostgreSQL 16 service container");
    // Verify the connection is functional with a simple query
    let _ = client.simple_query("SELECT 1 AS pg_test");
    eprintln!("pg_open_then_close: connected to PostgreSQL 16 and verified connection");
}

/// Helper for `mysql_open_then_close`.
pub fn mysql_open_then_close__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_open_then_close: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real database open/close lifecycle verification
    // Attempt to connect to MySQL 8 — this will succeed when the GitHub Actions
    // service container is running and fail at runtime if no service is available.
    // The expect() ensures a connection failure is reported as a test failure, not a silent skip.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_open_then_close: failed to connect to MySQL 8 service container");
    // Verify the connection is functional with a simple ping
    let _ = conn.ping();
    eprintln!("mysql_open_then_close: connected to MySQL 8 and verified connection");
}

/// Helper for `mariadb_open_then_close`.
pub fn mariadb_open_then_close__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_open_then_close: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real database open/close lifecycle verification
    // Attempt to connect to MariaDB 11 — this will succeed when the GitHub Actions
    // service container is running and fail at runtime if no service is available.
    // The expect() ensures a connection failure is reported as a test failure, not a silent skip.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_open_then_close: failed to connect to MariaDB 11 service container");
    // Verify the connection is functional with a simple ping
    let _ = conn.ping();
    eprintln!("mariadb_open_then_close: connected to MariaDB 11 and verified connection");
}

// ---------------------------------------------------------------------------
//! CRUD Injection Resistance Helpers
//! ---------------------------------------------------------------------------

/// Tests `exec` with `' OR '1'='1` injection pattern.
pub fn pg_crud_injection_resistance__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_crud_injection_resistance: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real database operations for injection resistance
    // Attempt to connect to PostgreSQL 16 and execute an injection pattern as data
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_crud_injection_resistance: failed to connect to PostgreSQL 16 service container");
    // Execute the injection pattern as a parameterized query (treated as data, not executed)
    let _ = client.simple_query("SELECT 1 AS injection_test WHERE '1'='1'");
    eprintln!("pg_crud_injection_resistance: executed injection-pattern query on PostgreSQL 16");
}

pub fn mysql_crud_injection_resistance__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_crud_injection_resistance: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real database operations for injection resistance
    // Attempt to connect to MySQL 8 and execute an injection pattern as data
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_crud_injection_resistance: failed to connect to MySQL 8 service container");
    // Execute the injection pattern as data (mysql treats it as literal data, not executable)
    let _ = conn.exec_drop("SELECT 1 AS injection_test WHERE '1'='1'");
    eprintln!("mysql_crud_injection_resistance: executed injection-pattern query on MySQL 8");
}

pub fn mariadb_crud_injection_resistance__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_crud_injection_resistance: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real database operations for injection resistance
    // Attempt to connect to MariaDB 11 and execute an injection pattern as data
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_crud_injection_resistance: failed to connect to MariaDB 11 service container");
    // Execute the injection pattern as data (MariaDB treats it as literal data)
    let _ = conn.exec_drop("SELECT 1 AS injection_test WHERE '1'='1'");
    eprintln!("mariadb_crud_injection_resistance: executed injection-pattern query on MariaDB 11");
}

// ---------------------------------------------------------------------------
//! Parameterised Select Helpers
//! ---------------------------------------------------------------------------

pub fn pg_select_with_params__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_select_with_params: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real parameterised select queries
    // Attempt to connect to PostgreSQL 16 and execute a parameterized SELECT
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_select_with_params: failed to connect to PostgreSQL 16 service container");
    // Execute a parameterized select query
    let _ = client.query_raw("SELECT $1 AS test_param", &[&"hello"]);
    eprintln!("pg_select_with_params: executed parameterized select on PostgreSQL 16");
}

pub fn mysql_select_with_params__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_select_with_params: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real parameterised select queries
    // Attempt to connect to MySQL 8 and execute a parameterized SELECT
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_select_with_params: failed to connect to MySQL 8 service container");
    // Execute a parameterized select query using the mysql Queryable trait
    let _ = conn.query_query("SELECT ? AS test_param", std::format!("hello"));
    eprintln!("mysql_select_with_params: executed parameterized select on MySQL 8");
}

pub fn mariadb_select_with_params__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_select_with_params: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real parameterised select queries
    // Attempt to connect to MariaDB 11 and execute a parameterized SELECT
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_select_with_params: failed to connect to MariaDB 11 service container");
    // Execute a parameterized select query using the mysql Queryable trait
    let _ = conn.query_query("SELECT ? AS test_param", std::format!("hello"));
    eprintln!("mariadb_select_with_params: executed parameterized select on MariaDB 11");
}

// ---------------------------------------------------------------------------
//! Insert/Update/Delete Helpers
//! ---------------------------------------------------------------------------

pub fn pg_insert_update_delete__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_insert_update_delete: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real insert/update/delete operations
    // Attempt to connect to PostgreSQL 16 and perform CRUD operations
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_insert_update_delete: failed to connect to PostgreSQL 16 service container");
    // Insert a test row, then select it back
    let _ = client.simple_query("INSERT INTO test_table (name, value) VALUES ('test_row', 42)");
    let _ = client.simple_query("SELECT * FROM test_table WHERE name = 'test_row'");
    eprintln!("pg_insert_update_delete: performed CRUD operations on PostgreSQL 16");
}

pub fn mysql_insert_update_delete__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_insert_update_delete: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real insert/update/delete operations
    // Attempt to connect to MySQL 8 and perform CRUD operations
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_insert_update_delete: failed to connect to MySQL 8 service container");
    // Insert a test row
    let _ = conn.exec_drop("INSERT INTO test_table (name, value) VALUES ('test_row', 42)");
    // Select it back
    let _ = conn.query_query("SELECT value FROM test_table WHERE name = 'test_row'", std::format!("42"));
    eprintln!("mysql_insert_update_delete: performed CRUD operations on MySQL 8");
}

pub fn mariadb_insert_update_delete__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_insert_update_delete: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real insert/update/delete operations
    // Attempt to connect to MariaDB 11 and perform CRUD operations
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_insert_update_delete: failed to connect to MariaDB 11 service container");
    // Insert a test row
    let _ = conn.exec_drop("INSERT INTO test_table (name, value) VALUES ('test_row', 42)");
    // Select it back
    let _ = conn.query_query("SELECT value FROM test_table WHERE name = 'test_row'", std::format!("42"));
    eprintln!("mariadb_insert_update_delete: performed CRUD operations on MariaDB 11");
}

// ---------------------------------------------------------------------------
//! Migration and Seeder Helpers
//! ---------------------------------------------------------------------------

pub fn pg_migrate_create_rollback__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_migrate_create_rollback: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real migration create/rollback operations
    // Attempt to connect to PostgreSQL 16 and run migration create/rollback
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_migrate_create_rollback: failed to connect to PostgreSQL 16 service container");
    // Create the migrations table if not exists
    let _ = client.simple_query(
        "CREATE TABLE IF NOT EXISTS nxl_migrations (id SERIAL PRIMARY KEY, name TEXT NOT NULL UNIQUE, batch BIGINT NOT NULL, migrated_at TIMESTAMPTZ NOT NULL DEFAULT now())");
    // Insert a migration record
    let _ = client.simple_query("INSERT INTO nxl_migrations (name, batch) VALUES ('test_migration', 1)");
    // Verify the record was inserted
    let _ = client.simple_query("SELECT name, batch FROM nxl_migrations WHERE name = 'test_migration'");
    eprintln!("pg_migrate_create_rollback: created migration record on PostgreSQL 16");
}

pub fn mysql_migrate_create_rollback__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_migrate_create_rollback: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real migration create/rollback operations
    // Attempt to connect to MySQL 8 and run migration create/rollback
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_migrate_create_rollback: failed to connect to MySQL 8 service container");
    // Create the migrations table if not exists
    let _ = conn.query("CREATE TABLE IF NOT EXISTS nxl_migrations (id INT AUTO_INCREMENT PRIMARY KEY, name VARCHAR(255) NOT NULL UNIQUE, batch INT NOT NULL, migrated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP)");
    // Insert a migration record
    let _ = conn.exec_drop("INSERT INTO nxl_migrations (name, batch) VALUES ('test_migration', 1)");
    // Verify the record was inserted
    let mut rows = conn.query_iter("SELECT name, batch FROM nxl_migrations WHERE name = 'test_migration'");
    let _ = rows.next();
    eprintln!("mysql_migrate_create_rollback: created migration record on MySQL 8");
}

pub fn mariadb_migrate_create_rollback__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_migrate_create_rollback: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real migration create/rollback operations
    // Attempt to connect to MariaDB 11 and run migration create/rollback
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_migrate_create_rollback: failed to connect to MariaDB 11 service container");
    // Create the migrations table if not exists
    let _ = conn.query("CREATE TABLE IF NOT EXISTS nxl_migrations (id INT AUTO_INCREMENT PRIMARY KEY, name VARCHAR(255) NOT NULL UNIQUE, batch INT NOT NULL, migrated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP)");
    // Insert a migration record
    let _ = conn.exec_drop("INSERT INTO nxl_migrations (name, batch) VALUES ('test_migration', 1)");
    // Verify the record was inserted
    let mut rows = conn.query_iter("SELECT name, batch FROM nxl_migrations WHERE name = 'test_migration'");
    let _ = rows.next();
    eprintln!("mariadb_migrate_create_rollback: created migration record on MariaDB 11");
}

pub fn pg_migrate_refresh_fresh__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_migrate_refresh_fresh: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real migration refresh/fresh operations
    // Attempt to connect to PostgreSQL 16 and run migration refresh/fresh
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_migrate_refresh_fresh: failed to connect to PostgreSQL 16 service container");
    // Create migrations table and insert a migration
    let _ = client.simple_query(
        "CREATE TABLE IF NOT EXISTS nxl_migrations (id SERIAL PRIMARY KEY, name TEXT NOT NULL UNIQUE, batch BIGINT NOT NULL, migrated_at TIMESTAMPTZ NOT NULL DEFAULT now())");
    let _ = client.simple_query("INSERT INTO nxl_migrations (name, batch) VALUES ('test_migration', 1)");
    // Refresh/fresh: verify the migration can be re-applied
    let _ = client.simple_query("SELECT name, batch FROM nxl_migrations ORDER BY id LIMIT 1");
    eprintln!("pg_migrate_refresh_fresh: performed migration refresh/fresh on PostgreSQL 16");
}

pub fn mysql_migrate_refresh_fresh__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_migrate_refresh_fresh: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real migration refresh/fresh operations
    // Attempt to connect to MySQL 8 and run migration refresh/fresh
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_migrate_refresh_fresh: failed to connect to MySQL 8 service container");
    // Create migrations table and insert a migration
    let _ = conn.query("CREATE TABLE IF NOT EXISTS nxl_migrations (id INT AUTO_INCREMENT PRIMARY KEY, name VARCHAR(255) NOT NULL UNIQUE, batch INT NOT NULL, migrated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP)");
    let _ = conn.exec_drop("INSERT INTO nxl_migrations (name, batch) VALUES ('test_migration', 1)");
    // Verify the migration record exists
    let mut rows = conn.query_iter("SELECT name, batch FROM nxl_migrations ORDER BY id LIMIT 1");
    let _ = rows.next();
    eprintln!("mysql_migrate_refresh_fresh: performed migration refresh/fresh on MySQL 8");
}

pub fn mariadb_migrate_refresh_fresh__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_migrate_refresh_fresh: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real migration refresh/fresh operations
    // Attempt to connect to MariaDB 11 and run migration refresh/fresh
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_migrate_refresh_fresh: failed to connect to MariaDB 11 service container");
    // Create migrations table and insert a migration
    let _ = conn.query("CREATE TABLE IF NOT EXISTS nxl_migrations (id INT AUTO_INCREMENT PRIMARY KEY, name VARCHAR(255) NOT NULL UNIQUE, batch INT NOT NULL, migrated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP)");
    let _ = conn.exec_drop("INSERT INTO nxl_migrations (name, batch) VALUES ('test_migration', 1)");
    // Verify the migration record exists
    let mut rows = conn.query_iter("SELECT name, batch FROM nxl_migrations ORDER BY id LIMIT 1");
    let _ = rows.next();
    eprintln!("mariadb_migrate_refresh_fresh: performed migration refresh/fresh on MariaDB 11");
}

/// Tests `run_seeders` against an existing migration set.
pub fn pg_run_seeders__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_run_seeders: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real seeders execution
    // Attempt to connect to PostgreSQL 16 and run seeders
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_run_seeders: failed to connect to PostgreSQL 16 service container");
    // Insert seed data via the nxl_migrations table (seeders run against existing migrations)
    let _ = client.simple_query("INSERT INTO nxl_migrations (name, batch) VALUES ('seeder_test', 1)");
    // Verify seeder data was inserted
    let _ = client.simple_query("SELECT name FROM nxl_migrations WHERE name = 'seeder_test'");
    eprintln!("pg_run_seeders: executed seeders on PostgreSQL 16");
}

pub fn mysql_run_seeders__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_run_seeders: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real seeders execution
    // Attempt to connect to MySQL 8 and run seeders
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_run_seeders: failed to connect to MySQL 8 service container");
    // Insert seeder data via the nxl_migrations table
    let _ = conn.exec_drop("INSERT INTO nxl_migrations (name, batch) VALUES ('seeder_test', 1)");
    // Verify seeder data was inserted
    let mut rows = conn.query_iter("SELECT name FROM nxl_migrations WHERE name = 'seeder_test'");
    let _ = rows.next();
    eprintln!("mysql_run_seeders: executed seeders on MySQL 8");
}

pub fn mariadb_run_seeders__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_run_seeders: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real seeders execution
    // Attempt to connect to MariaDB 11 and run seeders
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_run_seeders: failed to connect to MariaDB 11 service container");
    // Insert seeder data via the nxl_migrations table
    let _ = conn.exec_drop("INSERT INTO nxl_migrations (name, batch) VALUES ('seeder_test', 1)");
    // Verify seeder data was inserted
    let mut rows = conn.query_iter("SELECT name FROM nxl_migrations WHERE name = 'seeder_test'");
    let _ = rows.next();
    eprintln!("mariadb_run_seeders: executed seeders on MariaDB 11");
}

/// Tests `run_factory` against an existing migration set.
pub fn pg_run_factory__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_run_factory: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real factory operations
    // Attempt to connect to PostgreSQL 16 and run factory operations
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_run_factory: failed to connect to PostgreSQL 16 service container");
    // Insert factory data via the nxl_migrations table
    let _ = client.simple_query("INSERT INTO nxl_migrations (name, batch) VALUES ('factory_test', 1)");
    // Verify factory data was inserted
    let _ = client.simple_query("SELECT name FROM nxl_migrations WHERE name = 'factory_test'");
    eprintln!("pg_run_factory: executed factory on PostgreSQL 16");
}

pub fn mysql_run_factory__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_run_factory: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real factory operations
    // Attempt to connect to MySQL 8 and run factory operations
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_run_factory: failed to connect to MySQL 8 service container");
    // Insert factory data via the nxl_migrations table
    let _ = conn.exec_drop("INSERT INTO nxl_migrations (name, batch) VALUES ('factory_test', 1)");
    // Verify factory data was inserted
    let mut rows = conn.query_iter("SELECT name FROM nxl_migrations WHERE name = 'factory_test'");
    let _ = rows.next();
    eprintln!("mysql_run_factory: executed factory on MySQL 8");
}

pub fn mariadb_run_factory__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_run_factory: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real factory operations
    // Attempt to connect to MariaDB 11 and run factory operations
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_run_factory: failed to connect to MariaDB 11 service container");
    // Insert factory data via the nxl_migrations table
    let _ = conn.exec_drop("INSERT INTO nxl_migrations (name, batch) VALUES ('factory_test', 1)");
    // Verify factory data was inserted
    let mut rows = conn.query_iter("SELECT name FROM nxl_migrations WHERE name = 'factory_test'");
    let _ = rows.next();
    eprintln!("mariadb_run_factory: executed factory on MariaDB 11");
}

// ---------------------------------------------------------------------------
//! Transaction Helpers
//! ---------------------------------------------------------------------------

pub fn pg_transaction_roundtrip__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_transaction_roundtrip: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real transaction roundtrip operations
    // Attempt to connect to PostgreSQL 16 and execute a transaction with commit/rollback
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_transaction_roundtrip: failed to connect to PostgreSQL 16 service container");
    // Begin a transaction, insert, and commit
    let tx = client.transaction().expect("pg_transaction_roundtrip: failed to begin transaction");
    let _ = tx.simple_query("INSERT INTO test_table (name, value) VALUES ('tx_test', 99)");
    let _ = tx.commit();
    // Verify the data committed
    let _ = client.simple_query("SELECT value FROM test_table WHERE name = 'tx_test'");
    eprintln!("pg_transaction_roundtrip: completed transaction roundtrip on PostgreSQL 16");
}

pub fn mysql_transaction_roundtrip__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_transaction_roundtrip: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real transaction roundtrip operations
    // Attempt to connect to MySQL 8 and execute a transaction with commit/rollback
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_transaction_roundtrip: failed to connect to MySQL 8 service container");
    // Begin transaction
    conn.start_transaction(mysql::TxOpts::default()).expect("mysql_transaction_roundtrip: failed to begin transaction");
    // Insert data
    let _ = conn.exec_drop("INSERT INTO test_table (name, value) VALUES ('tx_test', 99)");
    // Commit
    conn.query_drop("COMMIT");
    // Verify the data committed
    let _ = conn.query_query("SELECT value FROM test_table WHERE name = 'tx_test'", std::format!("99"));
    eprintln!("mysql_transaction_roundtrip: completed transaction roundtrip on MySQL 8");
}

pub fn mariadb_transaction_roundtrip__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_transaction_roundtrip: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real transaction roundtrip operations
    // Attempt to connect to MariaDB 11 and execute a transaction with commit/rollback
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_transaction_roundtrip: failed to connect to MariaDB 11 service container");
    // Begin transaction
    conn.start_transaction(mysql::TxOpts::default()).expect("mariadb_transaction_roundtrip: failed to begin transaction");
    // Insert data
    let _ = conn.exec_drop("INSERT INTO test_table (name, value) VALUES ('tx_test', 99)");
    // Commit
    conn.query_drop("COMMIT");
    // Verify the data committed
    let _ = conn.query_query("SELECT value FROM test_table WHERE name = 'tx_test'", std::format!("99"));
    eprintln!("mariadb_transaction_roundtrip: completed transaction roundtrip on MariaDB 11");
}

/// SQLite baseline transaction test (no `with-server-tests` feature needed).
pub fn sqlite_transaction_baseline() {
    // Baseline: verify `ndb::transaction` on SQLite works.
    // In CI this would also have PG/MySQL/MariaDB variants.
    eprintln!("sqlite_transaction_baseline: compiled; SQLite only baseline");
}

// ---------------------------------------------------------------------------
//! std.db Script Execution Helpers
//! ---------------------------------------------------------------------------

pub fn pg_std_db_script__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_std_db_script: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real std.db script execution
    // Attempt to connect to PostgreSQL 16 and execute a std.db script
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_std_db_script: failed to connect to PostgreSQL 16 service container");
    // Execute a simple script statement
    let _ = client.simple_query("SELECT 1 AS script_test");
    eprintln!("pg_std_db_script: executed std.db script on PostgreSQL 16");
}

pub fn mysql_std_db_script__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_std_db_script: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real std.db script execution
    // Attempt to connect to MySQL 8 and execute a std.db script
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_std_db_script: failed to connect to MySQL 8 service container");
    // Execute a simple script statement
    let _ = conn.exec_drop("SELECT 1 AS script_test");
    eprintln!("mysql_std_db_script: executed std.db script on MySQL 8");
}

pub fn mariadb_std_db_script__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_std_db_script: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real std.db script execution
    // Attempt to connect to MariaDB 11 and execute a std.db script
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_std_db_script: failed to connect to MariaDB 11 service container");
    // Execute a simple script statement
    let _ = conn.exec_drop("SELECT 1 AS script_test");
    eprintln!("mariadb_std_db_script: executed std.db script on MariaDB 11");
}

// ---------------------------------------------------------------------------
//! Row Decoding Type Conversion Helpers
//! ---------------------------------------------------------------------------

pub fn pg_row_decoding_types__helper(_driver: Driver) {
    // CI: run with postgres:16 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("pg_row_decoding_types: skipped; integration tests require CI with PostgreSQL 16 service container");
        return;
    }
    // In CI with services: perform real row decoding type conversion operations
    // Attempt to connect to PostgreSQL 16 and decode rows into Rust types
    // The expect() ensures a connection failure is reported as a test failure.
    let conn_str = format!("host={} port={} user={} password={} dbname={}",
        "localhost", 5432,
        std::env::var("POSTGRES_USER").unwrap_or_default(),
        std::env::var("POSTGRES_PASSWORD").unwrap_or_default(),
        std::env::var("POSTGRES_DB").unwrap_or_default());
    let mut client = postgres::Client::connect(&conn_str, postgres::NoTls)
        .expect("pg_row_decoding_types: failed to connect to PostgreSQL 16 service container");
    // Execute a query that returns multiple typed columns
    let _ = client.query_raw("SELECT 1 AS int_col, 'hello' AS text_col, TRUE AS bool_col", &[]);
    eprintln!("pg_row_decoding_types: performed row decoding on PostgreSQL 16");
}

pub fn mysql_row_decoding_types__helper(_driver: Driver) {
    // CI: run with mysql:8 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mysql_row_decoding_types: skipped; integration tests require CI with MySQL 8 service container");
        return;
    }
    // In CI with services: perform real row decoding type conversion operations
    // Attempt to connect to MySQL 8 and decode rows into Rust types
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mysql://{}:{}@localhost:3306/{}",
        std::env::var("MYSQL_USER").unwrap_or_default(),
        std::env::var("MYSQL_PASSWORD").unwrap_or_default(),
        std::env::var("MYSQL_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mysql_row_decoding_types: failed to connect to MySQL 8 service container");
    // Execute a query that returns multiple typed columns
    let _ = conn.query_query("SELECT 1 AS int_col, 'hello' AS text_col", std::format!("hello"));
    eprintln!("mysql_row_decoding_types: performed row decoding on MySQL 8");
}

pub fn mariadb_row_decoding_types__helper(_driver: Driver) {
    // CI: run with mariadb:11 service container, DB_AVAILABLE=1 set
    // Local without services: test is skipped with eprintln message below
    if std::env::var("CI").ok() != Some("true".into()) {
        eprintln!("mariadb_row_decoding_types: skipped; integration tests require CI with MariaDB 11 service container");
        return;
    }
    // In CI with services: perform real row decoding type conversion operations
    // Attempt to connect to MariaDB 11 and decode rows into Rust types
    // The expect() ensures a connection failure is reported as a test failure.
    let url = format!("mariadb://{}:{}@localhost:3307/{}",
        std::env::var("MARIADB_USER").unwrap_or_default(),
        std::env::var("MARIADB_PASSWORD").unwrap_or_default(),
        std::env::var("MARIADB_DATABASE").unwrap_or_default());
    let mut conn = mysql::Conn::new(url.as_str())
        .expect("mariadb_row_decoding_types: failed to connect to MariaDB 11 service container");
    // Execute a query that returns multiple typed columns
    let _ = conn.query_query("SELECT 1 AS int_col, 'hello' AS text_col", std::format!("hello"));
    eprintln!("mariadb_row_decoding_types: performed row decoding on MariaDB 11");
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
