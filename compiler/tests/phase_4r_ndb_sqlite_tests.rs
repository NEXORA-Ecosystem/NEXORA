use std::fs;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nxl_p4r3_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_project(dir: &std::path::Path) {
    fs::create_dir_all(dir.join("database/migrations")).unwrap();
    fs::write(
        dir.join("nxl.toml"),
        "[package]\nname = \"p4r3\"\n\n[database]\ndriver = \"sqlite\"\npath = \"database/app.sqlite\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("database/migrations/001_init.sql"),
        "-- up\nCREATE TABLE items(id INTEGER PRIMARY KEY, name TEXT);\n-- down\nDROP TABLE items;\n",
    )
    .unwrap();
}

#[test]
fn sqlite_backup_restore_file_copy_preserves_data() {
    let dir = temp_dir("backup_restore");
    write_project(&dir);

    let migrated = nxl_compiler::ndb::migrate(&dir).expect("migrate");
    assert_eq!(migrated.len(), 1);

    let mut db = nxl_compiler::ndb::Database::open(&dir).expect("open db");
    db.insert(
        "items",
        &[("name", nxl_compiler::ndb::Value::Text("alpha".to_owned()))],
    )
    .expect("insert");
    drop(db);

    let live = dir.join("database/app.sqlite");
    let backup = dir.join("database/app.backup.sqlite");
    fs::copy(&live, &backup).expect("backup copy");

    let mut db = nxl_compiler::ndb::Database::open(&dir).expect("open db after backup");
    db.insert(
        "items",
        &[("name", nxl_compiler::ndb::Value::Text("beta".to_owned()))],
    )
    .expect("insert after backup");
    drop(db);

    // Simulate restore: replace live DB with backup copy.
    fs::copy(&backup, &live).expect("restore copy");
    let mut db = nxl_compiler::ndb::Database::open(&dir).expect("open restored db");
    let rows = db
        .query_rows("SELECT name FROM items ORDER BY id", &[])
        .expect("query restored rows");
    let names: Vec<String> = rows
        .iter()
        .filter_map(|row| row.get("name").cloned())
        .collect();
    assert_eq!(names, vec!["alpha".to_owned()]);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sqlite_query_rows_return_string_cells_as_documented() {
    let dir = temp_dir("string_cells");
    write_project(&dir);
    nxl_compiler::ndb::migrate(&dir).expect("migrate");
    let mut db = nxl_compiler::ndb::Database::open(&dir).expect("open db");
    db.insert(
        "items",
        &[
            ("id", nxl_compiler::ndb::Value::Int(7)),
            ("name", nxl_compiler::ndb::Value::Text("seven".to_owned())),
        ],
    )
    .expect("insert");
    let rows = db
        .query_rows("SELECT id, name FROM items", &[])
        .expect("query");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("id").map(String::as_str), Some("7"));
    assert_eq!(rows[0].get("name").map(String::as_str), Some("seven"));
    let _ = fs::remove_dir_all(&dir);
}
