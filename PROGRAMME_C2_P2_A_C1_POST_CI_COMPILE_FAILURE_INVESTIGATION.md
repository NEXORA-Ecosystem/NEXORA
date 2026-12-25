# PROGRAMME C2 P2-A C1 POST-CI COMPILATION FAILURE INVESTIGATION

**Repository**: `NEXORA-Ecosystem/NEXORA`
**Branch**: `main`
**Baseline HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`
**Failed commit**: `25ae8e1ffee5739384e74d7c83f5f2cef7278051`
**Workflow**: `.github/workflows/ndb-server-integration.yml`
**CI Run**: `#1` (Run ID: `51773443057`)
**Report Date**: Fri Dec 25 2026

## 1. Objective

Investigate the Rust compilation error that prevented the dedicated Ubuntu database integration workflow from executing its tests. The investigation is narrowly scoped to the ownership defect in `compiler/src/ndb.rs` and does not modify source code, tests, workflow files, or dependencies.

## 2. Confirmed Compiler Diagnostic

| Detail | Value |
|---|---|
| **File** | `compiler/src/ndb.rs` |
| **Function** | `db_drop()` |
| **Line** | 1338–1339 |
| **Diagnostic** | `error[E0382]: borrow of moved value: `cfg`` |
| **Explanation** | `Database::open_config(cfg, dir)` accepts `DatabaseConfig` by value, which **moves** `cfg`. The subsequent access to `cfg.dbname` on line 1339 is invalid because `cfg` has been moved into the function call. |

### 2.1 Exact Code Context

```rust
// Line 1334 - 1340 (from db_drop function)
            // 1. Drop the database via a maintenance client connection before
            //    attempting to open a config connection to it.
            drop_database_via_maintenance(&cfg, dir)?;
            // 2. Open the config connection (the database has been dropped;
            //    this step may succeed if the target database no longer exists,
            //    or may fail — either outcome is acceptable for the drop operation).
            let _ = Database::open_config(cfg, dir);
            Ok(format!("Dropped database at {}", cfg.dbname))  ← ERROR: cfg moved on line 1338
```

### 2.2 Function Signature

`Database::open_config()` at `compiler/src/ndb.rs:281`:
```rust
pub fn open_config(cfg: DatabaseConfig, dir: &Path) -> NdbResult<Database> {
```

The function accepts `DatabaseConfig` **by value**, which transfers ownership. After the call, `cfg` is no longer accessible.

## 3. Parent-Commit Comparison

| Element | Baseline `4e18cfc` | Failed `25ae8e1` | Status |
|---|---|---|---|
| `db_drop()` implementation | Identical ownership defect | Identical ownership defect | ✅ Same |
| `db_create()` implementation | Correct (uses returned `db.config().dbname`) | Correct (uses returned `db.config().dbname`) | ✅ Same |
| `DatabaseConfig` struct | Identical | Identical | ✅ Same |
| `Database::open_config()` signature | Identical | Identical | ✅ Same |
| Compiler error | Present | Present | ✅ Same |
| No source changes between baselines for this defect | ✅ Confirmed | — | — |

**Root cause confirmation**: The ownership defect exists in the baseline `4e18cfc` and was preserved in the failed commit `25ae8e1`. This is a pre-existing source compilation defect, not introduced by the workflow.

## 4. Relevant Source References

| File | Lines | Description |
|---|---|---|
| `compiler/src/ndb.rs` | 1314–1342 | `db_drop()` function with ownership error |
| `compiler/src/ndb.rs` | 1279–1312 | `db_create()` function — correct ownership pattern |
| `compiler/src/ndb.rs` | 89–112 | `DatabaseConfig` struct definition |
| `compiler/src/ndb.rs` | 281–291 | `Database::open_config()` function signature |
| `compiler/src/ndb.rs` | 1214–1247 | `create_database_via_maintenance()` — reference implementation |
| `compiler/src/ndb.rs` | 1249–1277 | `drop_database_via_maintenance()` — reference implementation |

## 5. Database Lifecycle Analysis

### 5.1 `db_create()` — Correct Pattern (Reference)

```rust
pub fn db_create(dir: &Path) -> NdbResult<String> {
    let cfg = DatabaseConfig::load(dir)?;          // cfg owned
    _ => {
        create_database_via_maintenance(&cfg, dir)?;  // borrows &cfg
        let mut db = Database::open_config(cfg, dir)?;  // MOVES cfg; returns Database handle
        let name = db.config().dbname.clone();           // uses handle, not cfg directly
        // ... uses db.config().display_target() etc.
    }
}
```

**Key**: `db_create()` uses the returned `Database` handle to access `dbname` via `db.config().dbname.clone()`. The `Database` struct retains the `cfg` field internally.

### 5.2 `db_drop()` — Defective Pattern (Investigated)

```rust
pub fn db_drop(dir: &Path) -> NdbResult<String> {
    let cfg = DatabaseConfig::load(dir)?;          // cfg owned
    _ => {
        drop_database_via_maintenance(&cfg, dir)?;    // borrows &cfg — OK
        let _ = Database::open_config(cfg, dir);      // MOVES cfg — ERROR downstream
        Ok(format!("Dropped database at {}", cfg.dbname))  // USE OF MOVED VALUE — ERROR
    }
}
```

**Key defect**: The post-drop `open_config()` call moves `cfg`, making `cfg.dbname` inaccessible on the following line. The function's intent is to report `"Dropped database at {dbname}"`, but the dbname is lost because `cfg` was moved.

### 5.3 Intent of the Post-Drop `open_config()` Call

The comment in `db_drop()` (lines 1335–1337) reads:
```rust
// 2. Open the config connection (the database has been dropped;
//    this step may succeed if the target database no longer exists,
//    or may fail — either outcome is acceptable for the drop operation).
```

**Intent**: The post-drop `open_config()` is a verification step. Its success or failure is acceptable either way — what matters is that the drop operation completes and the function reports the database location. The result is intentionally ignored (`let _ = ...`).

**Why it was added**: Likely to confirm the database no longer exists, or as a cleanup/verification step. However, the implementation incorrectly discards the config value needed for the return message.

## 6. Confirmed Facts vs. Inferred Risks

| Category | Finding |
|---|---|
| **Confirmed** | `db_drop()` at `compiler/src/ndb.rs:1338–1339` has `E0382: borrow of moved value: cfg` |
| **Confirmed** | `Database::open_config()` takes `DatabaseConfig` by value (line 281) |
| **Confirmed** | `db_create()` uses the correct pattern: returns `Database` handle, accesses `db.config().dbname` |
| **Confirmed** | The same ownership defect exists in the baseline `4e18cfc` and the failed `25ae8e1` |
| **Confirmed** | Three service containers (PostgreSQL 16, MySQL 8, MariaDB 11) started and passed health checks in workflow Run #1 |
| **Confirmed** | No integration tests executed — compilation failure blocked test execution |
| **Inferred** | The post-drop `open_config()` was intended as verification; its result was meant to be secondary to the drop report message |
| **Inferred** | The minimal fix is to save `cfg.dbname` before the move, preserving the return message semantics |

## 7. Stop Condition

Investigation complete. The compiler diagnostic, parent-commit comparison, and source references are all documented. No source files were modified. The ownership defect is a pre-existing compilation blocker that prevents the integration workflow from executing.

**Stop:** Investigation complete. No source modifications. Awaiting owner-directed remediation.

---
**No production-readiness or P2-A acceptance claim is authorised by this investigation.**