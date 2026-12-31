//! NDDB Server Integration Test Helpers
//!
//! Per-driver test logic for `ndb_server_integration_tests.rs`. Every database
//! operation in this module goes through the public `nxl_compiler::ndb` API
//! (`Database`, `ConnectionPool`, `Query`, `Value`, migrations, seeders,
//! factories and `ndb::transaction`); raw client crates are not used.
//!
//! # Execution policy
//!
//! There is no `with-server-tests` Cargo feature and `DB_AVAILABLE` is not
//! read by the suite. Live PostgreSQL 16, MySQL 8 and MariaDB 11 tests run
//! only when `NEXORA_RUN_SERVER_TESTS=1` is set, or when `CI=true` and all
//! three credential variables for that driver are present:
//! `POSTGRES_USER/PASSWORD/DATABASE`, `MYSQL_USER/PASSWORD/DATABASE`,
//! `MARIADB_USER/PASSWORD/DATABASE`. Hosts/ports are fixed to the CI service
//! mapping: localhost:5432 (PostgreSQL), localhost:3306 (MySQL),
//! localhost:3307 (MariaDB). All other runs skip with an explicit message.
//!
//! # Isolation
//!
//! Each server test creates uniquely named tables and drops them on scope
//! exit (including panics). Migration tests use uniquely named migration
//! records and delete their audit entries. Shared service databases are
//! never dropped.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use nxl_compiler::ndb::{
    self, ConnectionPool, Database, DatabaseConfig, Driver, NdbError, Query, Value,
};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Unique, identifier-safe suffix for tables, migration files and temp dirs.
pub fn unique_token(label: &str) -> String {
    let clean: String = label
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .take(20)
        .collect();
    format!("nxl_{}_{}_{}", clean, std::process::id(), COUNTER.fetch_add(1, Ordering::SeqCst))
}

/// Resolved live-server connection settings, or `None` when the explicit
/// execution policy does not permit live tests.
#[derive(Debug, Clone)]
pub struct ServerEnv {
    pub driver: Driver,
    pub host: &'static str,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub dbname: String,
}

impl ServerEnv {
    pub fn for_driver(driver: Driver) -> Option<Self> {
        let (host, port, prefix) = match driver {
            Driver::Postgres => ("localhost", 5432_u16, "POSTGRES"),
            Driver::Mysql => ("localhost", 3306_u16, "MYSQL"),
            Driver::MariaDb => ("localhost", 3307_u16, "MARIADB"),
            Driver::Sqlite => return None,
        };
        let explicit = std::env::var("NEXORA_RUN_SERVER_TESTS").ok().as_deref() == Some("1");
        let ci = std::env::var("CI").ok().as_deref() == Some("true");
        let keys = [
            format!("{prefix}_USER"),
            format!("{prefix}_PASSWORD"),
            format!("{prefix}_DATABASE"),
        ];
        if !explicit
            && (!ci || keys.iter().any(|k| std::env::var(k).map(|v| v.is_empty()).unwrap_or(true)))
        {
            eprintln!(
                "{}: skipped; set NEXORA_RUN_SERVER_TESTS=1 or CI=true with {} credentials",
                driver.name(),
                prefix
            );
            return None;
        }
        let read = |suffix: &str| -> String {
            std::env::var(format!("{prefix}_{suffix}")).unwrap_or_else(|_| {
                panic!("{}: missing {}_{} environment variable", driver.name(), prefix, suffix)
            })
        };
        Some(Self {
            driver,
            host,
            port,
            user: read("USER"),
            password: read("PASSWORD"),
            dbname: read("DATABASE"),
        })
    }

    pub fn config(&self) -> DatabaseConfig {
        DatabaseConfig {
            driver: self.driver.name().to_owned(),
            path: String::new(),
            host: self.host.to_owned(),
            port: self.port,
            user: self.user.clone(),
            password: self.password.clone(),
            dbname: self.dbname.clone(),
        }
    }

    /// Open via NDDB and assert the driver and port are the intended ones.
    /// For MariaDB, NDDB's `Database::connect_backend` uses the supported
    /// `mysql://` scheme with the configured port (3307), never `mariadb://`.
    pub fn open(&self) -> Database {
        let cfg = self.config();
        assert_eq!(cfg.port, self.port, "{}: port mismatch", self.driver.name());
        let db = Database::open_config(cfg, Path::new(".")).unwrap_or_else(|e| {
            panic!(
                "{}: NDDB Database::open_config failed at {}:{}: {e}",
                self.driver.name(),
                self.host,
                self.port
            )
        });
        assert_eq!(db.driver(), self.driver, "{}: unexpected NDDB driver", self.driver.name());
        db
    }

    pub fn placeholder(&self, i: usize) -> String {
        self.driver.placeholder(i)
    }
}

/// Best-effort RAII cleanup for the test's uniquely named table.
pub struct TestTable {
    env: ServerEnv,
    pub name: String,
}

impl TestTable {
    pub fn new(env: ServerEnv, label: &str) -> Self {
        Self::with_options(env, label, true)
    }

    pub fn without_unique_name(env: ServerEnv, label: &str) -> Self {
        Self::with_options(env, label, false)
    }

    fn with_options(env: ServerEnv, label: &str, unique_name: bool) -> Self {
        let name = unique_token(label);
        let mut db = env.open();
        create_table(&mut db, env.driver, &name, unique_name);
        Self { env, name }
    }
}

impl Drop for TestTable {
    fn drop(&mut self) {
        let Ok(mut db) = Database::open_config(self.env.config(), Path::new(".")) else {
            return;
        };
        let sql = format!("DROP TABLE IF EXISTS {}", self.name);
        let _ = db.exec_multi(&sql);
    }
}

/// Explicit table setup; `unique_name` controls the UNIQUE constraint used to
/// assert expected duplicate-key errors in CRUD tests.
pub fn create_table(db: &mut Database, driver: Driver, table: &str, unique_name: bool) {
    let unique = if unique_name { "UNIQUE" } else { "" };
    let ddl = match driver {
        Driver::Postgres => format!(
            "CREATE TABLE IF NOT EXISTS {table} (id SERIAL PRIMARY KEY, name TEXT NOT NULL {unique}, value TEXT NOT NULL, extra TEXT)"
        ),
        Driver::Mysql | Driver::MariaDb => format!(
            "CREATE TABLE IF NOT EXISTS {table} (id INT AUTO_INCREMENT PRIMARY KEY, name VARCHAR(255) NOT NULL {unique}, value VARCHAR(255) NOT NULL, extra VARCHAR(255))"
        ),
        Driver::Sqlite => format!(
            "CREATE TABLE IF NOT EXISTS {table} (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL {unique}, value TEXT NOT NULL, extra TEXT)"
        ),
    };
    db.exec_multi(&ddl)
        .unwrap_or_else(|e| panic!("{driver:?}: NDDB table setup for {table} failed: {e}"));
}

/// Fetch exactly one row/column value via NDDB and assert equality.
pub fn assert_single_value(
    db: &mut Database,
    sql: &str,
    params: &[Value],
    column: &str,
    expected: &str,
) {
    let rows = db.query_rows(sql, params).unwrap_or_else(|e| {
        panic!("NDDB query_rows failed for `{sql}`: {e}")
    });
    assert_eq!(rows.len(), 1, "expected 1 row for `{sql}`, got {}", rows.len());
    assert_eq!(
        rows[0].get(column).map(String::as_str),
        Some(expected),
        "unexpected `{column}` for `{sql}`"
    );
}

fn assert_probe(db: &mut Database) {
    assert_single_value(db, "SELECT 'ok' AS probe", &[], "probe", "ok");
}

/// Temporary project directory for NDDB file-based operations, removed on drop.
pub struct ProjectDir {
    pub path: PathBuf,
}

impl ProjectDir {
    pub fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(unique_token(label));
        fs::create_dir_all(&path).expect("create temp project directory");
        Self { path }
    }

    /// Write `nxl.toml` in the NDDB manifest format consumed by `DatabaseConfig::load`.
    pub fn setup(&self, env: &ServerEnv) {
        let text = format!(
            "[database]\ndriver = \"{}\"\nhost = \"{}\"\nport = {}\nuser = \"{}\"\npassword = \"{}\"\ndbname = \"{}\"\n",
            env.driver.name(),
            env.host,
            env.port,
            toml_escape(&env.user),
            toml_escape(&env.password),
            toml_escape(&env.dbname)
        );
        fs::write(self.path.join("nxl.toml"), text).expect("write nxl.toml");
        for sub in ["database/migrations", "database/seeders", "database/factories"] {
            fs::create_dir_all(self.path.join(sub)).expect("create project subdirectory");
        }
    }
}

impl Drop for ProjectDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn toml_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

// ── Generic NDDB scenarios ─────────────────────────────────────────────

fn open_then_close(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    {
        let mut db = env.open();
        assert_probe(&mut db);
    }
    let mut reopened = env.open();
    assert_probe(&mut reopened);
    assert_eq!(reopened.config().dbname, env.dbname);
    eprintln!("{}: NDDB open/close/reopen verified", driver.name());
}

fn crud_injection_resistance(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    let table = TestTable::new(env.clone(), "injection");
    let mut db = env.open();
    let p1 = env.placeholder(1);
    let payload = "' OR '1'='1";

    assert_eq!(
        db.insert(
            &table.name,
            &[("name", Value::Text("legit".into())), ("value", Value::Text("1".into()))]
        )
        .expect("NDDB insert legit"),
        1
    );
    // Untrusted value is bound as a parameter, never interpolated as SQL.
    let rows = db
        .query_rows(
            &format!("SELECT name FROM {} WHERE name = {p1}", table.name),
            &[Value::Text(payload.into())],
        )
        .expect("NDDB parameterized select");
    assert!(rows.is_empty(), "injection payload matched rows: {rows:?}");
    assert_eq!(
        db.count(&Query::table(&table.name).where_eq("name", Value::Text(payload.into())))
            .expect("NDDB count"),
        0
    );
    // The same payload inserted as data round-trips verbatim.
    assert_eq!(
        db.insert(
            &table.name,
            &[("name", Value::Text(payload.into())), ("value", Value::Text("safe".into()))]
        )
        .expect("NDDB insert payload as data"),
        1
    );
    assert_single_value(
        &mut db,
        &format!("SELECT value FROM {} WHERE name = {p1}", table.name),
        &[Value::Text(payload.into())],
        "value",
        "safe",
    );
    // Expected error: invalid SQL is surfaced, never swallowed.
    assert!(
        db.query_rows("SELECT * FROM nxl_missing_table_check", &[]).is_err(),
        "{}: missing table must return Err",
        driver.name()
    );
    eprintln!("{}: NDDB injection resistance and error propagation verified", driver.name());
}

fn select_with_params(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    let table = TestTable::new(env.clone(), "select_params");
    let mut db = env.open();
    let p1 = env.placeholder(1);

    for (name, value) in [("alpha", "10"), ("beta", "20")] {
        assert_eq!(
            db.insert(
                &table.name,
                &[("name", Value::Text(name.into())), ("value", Value::Text(value.into()))]
            )
            .expect("NDDB insert"),
            1
        );
    }
    let rows = db
        .query_rows(
            &format!("SELECT name, value FROM {} WHERE name = {p1}", table.name),
            &[Value::Text("alpha".into())],
        )
        .expect("NDDB query_rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("name").map(String::as_str), Some("alpha"));
    assert_eq!(rows[0].get("value").map(String::as_str), Some("10"));

    let q = Query::table(&table.name)
        .select(&["name", "value"])
        .where_eq("name", Value::Text("beta".into()));
    let first = db.first(&q).expect("NDDB first");
    assert_eq!(first.as_ref().and_then(|r| r.get("value")).map(String::as_str), Some("20"));
    assert_eq!(db.count(&q).expect("NDDB count"), 1);
    assert!(
        db.query_rows(&format!("SELECT name FROM {} WHERE name = {p1}", table.name), &[]).is_err(),
        "{}: missing bind parameter must fail",
        driver.name()
    );
    eprintln!("{}: NDDB parameterized select verified", driver.name());
}

fn insert_update_delete(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    let table = TestTable::new(env.clone(), "crud");
    let mut db = env.open();
    let p1 = env.placeholder(1);

    assert_eq!(
        db.insert(
            &table.name,
            &[("name", Value::Text("row_1".into())), ("value", Value::Text("42".into()))]
        )
        .expect("NDDB insert"),
        1
    );
    assert_single_value(
        &mut db,
        &format!("SELECT value FROM {} WHERE name = {p1}", table.name),
        &[Value::Text("row_1".into())],
        "value",
        "42",
    );
    assert!(
        db.insert(
            &table.name,
            &[("name", Value::Text("row_1".into())), ("value", Value::Text("99".into()))]
        )
        .is_err(),
        "{}: duplicate UNIQUE name must return Err",
        driver.name()
    );
    assert_eq!(
        db.update(
            &table.name,
            &[("value", Value::Text("77".into()))],
            "name",
            Value::Text("row_1".into())
        )
        .expect("NDDB update"),
        1
    );
    assert_single_value(
        &mut db,
        &format!("SELECT value FROM {} WHERE name = {p1}", table.name),
        &[Value::Text("row_1".into())],
        "value",
        "77",
    );
    assert_eq!(
        db.delete(&table.name, "name", Value::Text("row_1".into())).expect("NDDB delete"),
        1
    );
    assert_eq!(db.count(&Query::table(&table.name)).expect("NDDB count"), 0);
    eprintln!("{}: NDDB insert/update/delete verified", driver.name());
}

fn migrate_create_rollback(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    let project = ProjectDir::new("migrate");
    project.setup(&env);
    let table = unique_token("mig_table");
    let migration_name = format!("{}.sql", unique_token("mig"));
    let sql = format!(
        "-- up\nCREATE TABLE {table} (name TEXT NOT NULL)\n-- down\nDROP TABLE {table}\n"
    );
    fs::write(project.path.join("database/migrations").join(&migration_name), sql)
        .expect("write migration");

    let applied = ndb::migrate(&project.path).expect("NDDB migrate");
    assert_eq!(applied, vec![migration_name.clone()]);
    let status = ndb::migration_status(&project.path).expect("NDDB migration_status");
    assert!(status.iter().any(|(n, b)| n == &migration_name && b.is_some()));

    let rolled = ndb::rollback(&project.path).expect("NDDB rollback");
    assert_eq!(rolled, vec![migration_name.clone()]);
    let status = ndb::migration_status(&project.path).expect("NDDB migration_status");
    assert_eq!(
        status.iter().find(|(n, _)| n == &migration_name).and_then(|(_, b)| *b),
        None
    );
    let audit = ndb::migration_audit(&project.path).expect("NDDB migration_audit");
    assert_eq!(
        audit.iter().filter(|e| e.name == migration_name).count(),
        2,
        "expected one up and one down audit entry"
    );
    assert!(audit.iter().any(|e| e.name == migration_name && e.direction == "up" && e.outcome == "ok"));
    assert!(audit.iter().any(|e| e.name == migration_name && e.direction == "down" && e.outcome == "ok"));

    let mut db = env.open();
    let p1 = env.placeholder(1);
    db.exec(
        &format!("DELETE FROM nxl_migration_log WHERE name = {p1}"),
        &[Value::Text(migration_name)],
    )
    .expect("clean migration audit rows");
    eprintln!("{}: NDDB migrate/rollback verified", driver.name());
}

fn migrate_refresh_fresh(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    // `ndb::fresh` calls `db_drop`, which would destroy the shared CI database;
    // use `ndb::refresh` (rollback all + migrate) instead.
    let project = ProjectDir::new("refresh");
    project.setup(&env);
    let table = unique_token("refresh_table");
    let migration_name = format!("{}.sql", unique_token("refresh_mig"));
    let sql = format!(
        "-- up\nCREATE TABLE {table} (name TEXT NOT NULL)\n-- down\nDROP TABLE {table}\n"
    );
    fs::write(project.path.join("database/migrations").join(&migration_name), sql)
        .expect("write migration");

    assert_eq!(ndb::migrate(&project.path).expect("initial migrate"), vec![migration_name.clone()]);
    let (rolled, ran) = ndb::refresh(&project.path).expect("NDDB refresh");
    assert_eq!(rolled, vec![migration_name.clone()]);
    assert_eq!(ran, vec![migration_name.clone()]);
    let status = ndb::migration_status(&project.path).expect("NDDB migration_status");
    assert!(status.iter().any(|(n, b)| n == &migration_name && b.is_some()));
    assert_eq!(ndb::rollback(&project.path).expect("final rollback"), vec![migration_name.clone()]);

    let mut db = env.open();
    let p1 = env.placeholder(1);
    db.exec(
        &format!("DELETE FROM nxl_migration_log WHERE name = {p1}"),
        &[Value::Text(migration_name)],
    )
    .expect("clean migration audit rows");
    eprintln!("{}: NDDB refresh verified", driver.name());
}

fn run_seeders(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    // Migrations and seeders share the NDDB transaction/project path.
    migrate_create_rollback(driver);
    migrate_refresh_fresh(driver);
    let table = TestTable::without_unique_name(env.clone(), "seeder");
    let project = ProjectDir::new("seeders");
    project.setup(&env);
    let seeder_name = format!("{}.sql", unique_token("seeder"));
    fs::write(
        project.path.join("database/seeders").join(&seeder_name),
        format!("INSERT INTO {} (name, value) VALUES ('seeded', '100')", table.name),
    )
    .expect("write seeder");

    let ran = ndb::run_seeders(&project.path).expect("NDDB run_seeders");
    assert_eq!(ran, vec![seeder_name]);
    let mut db = env.open();
    assert_eq!(db.count(&Query::table(&table.name)).expect("NDDB count"), 1);
    assert_single_value(
        &mut db,
        &format!("SELECT value FROM {} WHERE name = 'seeded'", table.name),
        &[],
        "value",
        "100",
    );
    eprintln!("{}: NDDB run_seeders verified", driver.name());
}

fn run_factory(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    let table = TestTable::without_unique_name(env.clone(), "factory");
    let project = ProjectDir::new("factory");
    project.setup(&env);
    let factory_name = unique_token("factory");
    fs::write(
        project.path.join("database/factories").join(format!("{factory_name}.sql")),
        format!("INSERT INTO {} (name, value) VALUES ('f', '7')", table.name),
    )
    .expect("write factory");

    let count = ndb::run_factory(&project.path, &factory_name, 3).expect("NDDB run_factory");
    assert_eq!(count, 3);
    let mut db = env.open();
    assert_eq!(db.count(&Query::table(&table.name)).expect("NDDB count"), 3);
    assert!(
        ndb::run_factory(&project.path, "nxl_missing_factory", 1).is_err(),
        "{}: missing factory must return Err",
        driver.name()
    );
    eprintln!("{}: NDDB run_factory verified", driver.name());
}

fn transaction_roundtrip(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    let table = TestTable::new(env.clone(), "tx");
    let p1 = env.placeholder(1);
    let insert_sql = format!("INSERT INTO {} (name, value) VALUES ({p1}, '99')", table.name);

    {
        let mut db = env.open();
        db.exec_multi("BEGIN").expect("NDDB BEGIN");
        assert_eq!(
            db.exec(&insert_sql, &[Value::Text("tx_commit".into())]).expect("tx insert"),
            1
        );
        db.exec_multi("COMMIT").expect("NDDB COMMIT");

        db.exec_multi("BEGIN").expect("NDDB BEGIN");
        assert_eq!(
            db.exec(&insert_sql, &[Value::Text("tx_rollback".into())]).expect("tx insert"),
            1
        );
        db.exec_multi("ROLLBACK").expect("NDDB ROLLBACK");

        db.exec_multi("BEGIN").expect("NDDB BEGIN");
        assert!(db.exec(&insert_sql, &[]).is_err(), "missing parameter must fail inside tx");
        db.exec_multi("ROLLBACK").expect("NDDB ROLLBACK after error");
    }

    // Verification on a fresh NDDB connection after commit/rollback completed.
    let mut verify = env.open();
    assert_eq!(verify.count(&Query::table(&table.name)).expect("NDDB count"), 1);
    assert_single_value(
        &mut verify,
        &format!("SELECT value FROM {} WHERE name = {p1}", table.name),
        &[Value::Text("tx_commit".into())],
        "value",
        "99",
    );
    let missing = verify
        .query_rows(
            &format!("SELECT name FROM {} WHERE name = {p1}", table.name),
            &[Value::Text("tx_rollback".into())],
        )
        .expect("NDDB verify rollback");
    assert!(missing.is_empty(), "rolled-back row must not exist");
    eprintln!("{}: NDDB commit/rollback verified", driver.name());
}

fn std_db_script(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    let table = TestTable::new(env.clone(), "script");
    let mut db = env.open();
    let script = format!(
        "INSERT INTO {} (name, value) VALUES ('script_1', '11');\nINSERT INTO {} (name, value) VALUES ('script_2', '22')",
        table.name, table.name
    );
    db.exec_multi(&script).expect("NDDB exec_multi script");
    assert_eq!(db.count(&Query::table(&table.name)).expect("NDDB count"), 2);
    assert_single_value(
        &mut db,
        &format!("SELECT value FROM {} WHERE name = 'script_2'", table.name),
        &[],
        "value",
        "22",
    );
    assert!(
        db.exec_multi("INSERT INTO nxl_missing_script_table (name) VALUES ('x')").is_err(),
        "{}: invalid script must return Err",
        driver.name()
    );
    eprintln!("{}: NDDB script execution verified", driver.name());
}

fn row_decoding_types(driver: Driver) {
    let Some(env) = ServerEnv::for_driver(driver) else { return };
    let table = TestTable::new(env.clone(), "types");
    let mut db = env.open();

    assert_eq!(
        db.insert(
            &table.name,
            &[
                ("name", Value::Text("typed".into())),
                ("value", Value::Text("42".into())),
                ("extra", Value::Text("3.5|true|hello".into())),
            ]
        )
        .expect("NDDB insert typed"),
        1
    );
    assert_eq!(
        db.insert(
            &table.name,
            &[
                ("name", Value::Text("nulls".into())),
                ("value", Value::Text("-7".into())),
                ("extra", Value::Null),
            ]
        )
        .expect("NDDB insert null"),
        1
    );
    let rows = db
        .query_rows(&format!("SELECT name, value, extra FROM {} ORDER BY name", table.name), &[])
        .expect("NDDB query_rows");
    assert_eq!(rows.len(), 2);
    assert!(rows[0].contains_key("name") && rows[0].contains_key("value") && rows[0].contains_key("extra"));
    assert_eq!(ndb::row_text(&rows[0], "name").expect("row_text"), "nulls");
    assert_eq!(ndb::row_i64(&rows[0], "value").expect("row_i64"), -7);
    assert_eq!(rows[0].get("extra").map(String::as_str), Some("NULL"));
    assert_eq!(ndb::row_text(&rows[1], "name").expect("row_text"), "typed");
    assert_eq!(ndb::row_i64(&rows[1], "value").expect("row_i64"), 42);
    let parts: Vec<&str> = ndb::row_text(&rows[1], "extra").expect("row_text").split('|').collect();
    assert_eq!(parts, vec!["3.5", "true", "hello"]);
    assert!(parts[0].parse::<f64>().is_ok(), "float text must parse as f64");
    assert_eq!(parts[1], "true");
    assert!(
        ndb::row_i64(&rows[1], "extra").is_err(),
        "{}: non-integer text must fail i64 conversion",
        driver.name()
    );
    eprintln!("{}: NDDB row decoding and type conversion verified", driver.name());
}

// ── SQLite / pool baselines (NDDB, no live server required) ─────────────

fn sqlite_project(label: &str) -> ProjectDir {
    let project = ProjectDir::new(label);
    fs::write(
        project.path.join("nxl.toml"),
        "[database]\ndriver = \"sqlite\"\npath = \"database/database.sqlite\"\n",
    )
    .expect("write sqlite nxl.toml");
    project
}

pub fn sqlite_transaction_baseline() {
    let project = sqlite_project("sqlite_tx");
    let conn = ndb::connect(&project.path).expect("NDDB connect sqlite");
    conn.execute_batch("CREATE TABLE nxl_baseline_tx (name TEXT NOT NULL UNIQUE, value TEXT NOT NULL)")
        .expect("create sqlite baseline table");

    ndb::transaction(&conn, |c| {
        c.execute("INSERT INTO nxl_baseline_tx (name, value) VALUES ('committed', '1')", [])?;
        Ok(())
    })
    .expect("NDDB transaction commit");
    let value: String = conn
        .query_row("SELECT value FROM nxl_baseline_tx WHERE name = 'committed'", [], |r| r.get(0))
        .expect("read committed row");
    assert_eq!(value, "1");

    let err: ndb::NdbResult<()> = ndb::transaction(&conn, |c| {
        c.execute("INSERT INTO nxl_baseline_tx (name, value) VALUES ('rolled_back', '2')", [])?;
        Err(NdbError::Config("intentional rollback".into()))
    });
    assert!(err.is_err(), "intentional rollback must return Err");
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM nxl_baseline_tx WHERE name = 'rolled_back'", [], |r| r.get(0))
        .expect("read rolled-back count");
    assert_eq!(count, 0, "rolled-back row must not exist");
    eprintln!("sqlite_transaction_baseline: NDDB transaction commit/rollback verified");
}

pub fn pool_sequential_reuse_baseline() {
    let project = sqlite_project("pool_seq");
    let pool = ConnectionPool::new(&project.path, 2).expect("NDDB ConnectionPool::new");
    assert_eq!(pool.max_size(), 2);
    for i in 0..3 {
        let mut connection = pool.get().expect("NDDB pool.get");
        let db = connection.database_mut();
        db.exec_multi("CREATE TABLE IF NOT EXISTS nxl_pool_seq (id INTEGER PRIMARY KEY, tag TEXT NOT NULL)")
            .expect("create pool table");
        db.exec("INSERT INTO nxl_pool_seq (tag) VALUES (?)", &[Value::Text(format!("seq_{i}"))])
            .expect("insert pool row");
    }
    assert_eq!(pool.live_count(), 1, "sequential reuse must not create extra connections");
    assert_eq!(pool.idle_count(), 1);
    let mut connection = pool.get().expect("NDDB pool.get");
    assert_eq!(
        connection.database_mut().count(&Query::table("nxl_pool_seq")).expect("NDDB count"),
        3
    );
    eprintln!("pool_sequential_reuse_baseline: NDDB pool reuse verified");
}

pub fn pool_capacity_reservation_atomic_test() {
    let project = sqlite_project("pool_atomic");
    let pool = ConnectionPool::new(&project.path, 2).expect("NDDB ConnectionPool::new");
    let results: Vec<usize> = thread::scope(|scope| {
        let handles: Vec<_> = (0..4)
            .map(|i| {
                let pool = &pool;
                scope.spawn(move || {
                    let mut connection = pool.get().expect("NDDB pool.get under contention");
                    assert!(pool.live_count() <= pool.max_size(), "pool exceeded max_size");
                    let rows = connection.query_rows("SELECT 'ok' AS probe", &[]).expect("probe");
                    assert_eq!(rows.len(), 1);
                    thread::sleep(Duration::from_millis(10));
                    drop(connection);
                    i
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("pool worker thread")).collect()
    });
    assert_eq!(results, vec![0, 1, 2, 3]);
    assert!(pool.live_count() <= 2, "pool exceeded max_size: {}", pool.live_count());
    assert_eq!(pool.idle_count(), pool.live_count(), "all connections must return to the pool");
    eprintln!("pool_capacity_reservation_atomic_test: NDDB pool capacity verified");
}

pub fn pool_health_check_on_release_test() {
    let project = sqlite_project("pool_health");
    let pool = ConnectionPool::new(&project.path, 1).expect("NDDB ConnectionPool::new");
    {
        let mut connection = pool.get().expect("NDDB pool.get");
        let db = connection.database_mut();
        db.exec_multi("CREATE TABLE nxl_pool_health (value TEXT NOT NULL)").expect("create health table");
        db.exec("INSERT INTO nxl_pool_health (value) VALUES ('healthy')", &[]).expect("insert health row");
    }
    assert_eq!(pool.idle_count(), 1, "released healthy connection must be idle");
    assert_eq!(pool.live_count(), 1);
    {
        let mut connection = pool.get().expect("NDDB pool.get reused");
        assert_single_value(
            connection.database_mut(),
            "SELECT value FROM nxl_pool_health",
            &[],
            "value",
            "healthy",
        );
    }
    assert_eq!(pool.live_count(), 1, "healthy connection must be reused, not recreated");
    assert_eq!(pool.idle_count(), 1);
    eprintln!("pool_health_check_on_release_test: NDDB pool health check verified");
}

/// PostgreSQL 16 pool concurrency/capacity (Criterion 9). Uses a disposable
/// temp project config pointing at the CI/local PG service; no schema mutation.
///
/// Coordination is bounded by 30s recv_timeout on channel handoffs only.
/// DB/pool operations rely on configured timeouts and the CI job timeout as
/// outer safeguard; no claim is made that every blocking DB operation is
/// internally bounded unless separately verified.
pub fn pg_pool_concurrency_baseline() {
    let Some(env) = ServerEnv::for_driver(Driver::Postgres) else {
        return;
    };
    let project = ProjectDir::new("pg_pool");
    project.setup(&env);

    let pool = ConnectionPool::new(&project.path, 2).expect("NDDB PG ConnectionPool::new");
    assert_eq!(pool.max_size(), 2);
    assert_eq!(pool.idle_count(), 0);
    assert_eq!(pool.live_count(), 0);

    let (acq_tx, acq_rx) = std::sync::mpsc::channel::<usize>();
    let (rel_tx, rel_rx) = std::sync::mpsc::channel::<()>();
    let rel_rx = std::sync::Arc::new(std::sync::Mutex::new(rel_rx));
    let (start_tx, start_rx) = std::sync::mpsc::channel::<()>();
    let start_rx = std::sync::Arc::new(std::sync::Mutex::new(start_rx));
    let timeout = Duration::from_secs(30);

    let results: Vec<usize> = thread::scope(|scope| {
        // Two holders acquire and HOLD separate PG connections simultaneously.
        let holders: Vec<_> = (0..2)
            .map(|i| {
                let pool = &pool;
                let acq_tx = acq_tx.clone();
                let rel_rx = std::sync::Arc::clone(&rel_rx);
                let start_tx = start_tx.clone();
                scope.spawn(move || {
                    let mut connection = pool.get().expect("NDDB PG pool.get (holder)");
                    let rows = connection
                        .query_rows("SELECT 'holder' AS role", &[])
                        .expect("NDDB PG holder probe");
                    assert_eq!(rows[0].get("role").map(String::as_str), Some("holder"));
                    acq_tx.send(i).expect("signal acquired");
                    rel_rx
                        .lock()
                        .expect("release lock")
                        .recv_timeout(timeout)
                        .expect("holder release signal timed out");
                    drop(connection);
                    start_tx.send(()).expect("signal extra start");
                    i
                })
            })
            .collect();
        drop(acq_tx); // main observes only holder signals

        // Main observes both held at once (bounded channel coordination).
        let mut acquired_ids = vec![
            acq_rx.recv_timeout(timeout).expect("holder 1 acquire timed out"),
            acq_rx.recv_timeout(timeout).expect("holder 2 acquire timed out"),
        ];
        acquired_ids.sort();
        assert_eq!(acquired_ids, vec![0, 1]);
        assert_eq!(pool.live_count(), 2, "two PG connections must be held simultaneously");
        assert_eq!(pool.idle_count(), 0, "no PG connection may be idle while both held");
        assert!(pool.live_count() <= pool.max_size(), "PG pool exceeded max_size while held");

        // Deterministic release of both holders.
        rel_tx.send(()).expect("release holder A");
        rel_tx.send(()).expect("release holder B");

        // Remaining workers start only after holders released, then complete.
        let extras: Vec<_> = (2..4)
            .map(|i| {
                let pool = &pool;
                let start_rx = std::sync::Arc::clone(&start_rx);
                scope.spawn(move || {
                    start_rx
                        .lock()
                        .expect("start lock")
                        .recv_timeout(timeout)
                        .expect("extra start timed out");
                    let mut connection = pool.get().expect("NDDB PG pool.get (extra)");
                    assert!(
                        pool.live_count() <= pool.max_size(),
                        "PG pool exceeded max_size after release: live={} max={}",
                        pool.live_count(),
                        pool.max_size()
                    );
                    let rows = connection
                        .query_rows("SELECT 1 AS reused", &[])
                        .expect("NDDB PG extra probe");
                    assert_eq!(rows[0].get("reused").map(String::as_str), Some("1"));
                    drop(connection);
                    i
                })
            })
            .collect();

        let mut out = Vec::new();
        out.extend(holders.into_iter().map(|h| h.join().expect("PG holder thread panicked")));
        out.extend(extras.into_iter().map(|h| h.join().expect("PG extra thread panicked")));
        out
    });

    let mut results = results;
    results.sort();
    assert_eq!(results, vec![0, 1, 2, 3]);
    assert!(pool.live_count() <= 2, "PG pool exceeded max_size: {}", pool.live_count());
    assert!(pool.live_count() >= 1, "PG pool should have created at least one connection");
    assert_eq!(pool.idle_count(), pool.live_count(), "all PG connections must be returned to pool");

    // Returned connection is successfully reused.
    {
        let mut connection = pool.get().expect("NDDB PG pool.get after return");
        let rows = connection
            .query_rows("SELECT 'reused' AS status", &[])
            .expect("NDDB PG reused-connection query");
        assert_eq!(rows[0].get("status").map(String::as_str), Some("reused"));
    }
    assert_eq!(pool.idle_count(), pool.live_count(), "reused PG connection must return to pool");
    eprintln!("pg_pool_concurrency_baseline: NDDB PostgreSQL pool concurrency verified");
}

// ── Per-driver helper entry points ─────────────────────────────────────

pub fn pg_open_then_close_helper(driver: Driver) { open_then_close(driver); }
pub fn mysql_open_then_close_helper(driver: Driver) { open_then_close(driver); }
pub fn mariadb_open_then_close_helper(driver: Driver) { open_then_close(driver); }

pub fn pg_crud_injection_resistance_helper(driver: Driver) { crud_injection_resistance(driver); }
pub fn mysql_crud_injection_resistance_helper(driver: Driver) { crud_injection_resistance(driver); }
pub fn mariadb_crud_injection_resistance_helper(driver: Driver) { crud_injection_resistance(driver); }

pub fn pg_select_with_params_helper(driver: Driver) { select_with_params(driver); }
pub fn mysql_select_with_params_helper(driver: Driver) { select_with_params(driver); }
pub fn mariadb_select_with_params_helper(driver: Driver) { select_with_params(driver); }

pub fn pg_insert_update_delete_helper(driver: Driver) { insert_update_delete(driver); }
pub fn mysql_insert_update_delete_helper(driver: Driver) { insert_update_delete(driver); }
pub fn mariadb_insert_update_delete_helper(driver: Driver) { insert_update_delete(driver); }

pub fn pg_run_seeders_helper(driver: Driver) { run_seeders(driver); }
pub fn mysql_run_seeders_helper(driver: Driver) { run_seeders(driver); }
pub fn mariadb_run_seeders_helper(driver: Driver) { run_seeders(driver); }

pub fn pg_run_factory_helper(driver: Driver) { run_factory(driver); }
pub fn mysql_run_factory_helper(driver: Driver) { run_factory(driver); }
pub fn mariadb_run_factory_helper(driver: Driver) { run_factory(driver); }

pub fn pg_transaction_roundtrip_helper(driver: Driver) { transaction_roundtrip(driver); }
pub fn mysql_transaction_roundtrip_helper(driver: Driver) { transaction_roundtrip(driver); }
pub fn mariadb_transaction_roundtrip_helper(driver: Driver) { transaction_roundtrip(driver); }

pub fn pg_std_db_script_helper(driver: Driver) { std_db_script(driver); }
pub fn mysql_std_db_script_helper(driver: Driver) { std_db_script(driver); }
pub fn mariadb_std_db_script_helper(driver: Driver) { std_db_script(driver); }

pub fn pg_row_decoding_types_helper(driver: Driver) { row_decoding_types(driver); }
pub fn mysql_row_decoding_types_helper(driver: Driver) { row_decoding_types(driver); }
pub fn mariadb_row_decoding_types_helper(driver: Driver) { row_decoding_types(driver); }

// End of `compiler/tests/ndb_server_helpers/mod.rs`
