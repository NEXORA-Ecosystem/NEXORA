# PROGRAMME C2 P2-A C1 DB_DROP OWNERSHIP REMEDIATION PROPOSAL

**Repository**: `NEXORA-Ecosystem/NEXORA`
**Branch**: `main`
**Baseline HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`
**Failed commit**: `25ae8e1ffee5739384e74d7c83f5f2cef7278051`
**Affected file**: `compiler/src/ndb.rs`
**Function**: `db_drop()` (lines 1314–1342)
**Report Date**: Fri Dec 25 2026

## 1. Overview

This proposal investigates and documents the minimal ownership correction for the Rust compilation error `E0382: borrow of moved value: cfg` in `db_drop()`. The proposal does not implement the correction; it documents the analysis and recommends a minimal fix for owner authorization.

**P2-A Status**: Investigation and proposal complete. No source modifications performed.

## 2. Alternatives Evaluated

### Alternative 1: Preserve `cfg.dbname` before moving `cfg`

```rust
let dbname = cfg.dbname.clone();
let _ = Database::open_config(cfg, dir);
Ok(format!("Dropped database at {}", dbname))
```

**Ownership and borrowing implications**:
- `cfg.dbname` is cloned before `cfg` is moved into `Database::open_config()`.
- After the call, `cfg` is discarded (result ignored via `let _`).
- `dbname` holds the cloned `String` and is used for the return message.
- No lingering borrows of `cfg`; `cfg` is fully consumed by the function call.

**Runtime behaviour**:
- The `open_config()` call executes as before; its success/failure is irrelevant to the return message.
- The function returns `"Dropped database at {dbname}"` where `dbname` is the original database name from `nxl.toml`.
- Behaviour is idempotent: the same `dbname` is reported regardless of whether `open_config()` succeeds or fails.

**Compatibility risks**:
- None. The change only affects the local scope of `db_drop()`.
- No API surface change.
- No driver-specific behaviour change.

**Performance or allocation impact**:
- One `String` clone per `db_drop()` call. `DatabaseConfig::dbname` is a `String` (typically small, e.g., `"nxl"` or `"test_db"`).
- Negligible impact; the clone is required to preserve the return message semantics.

**Regression-test requirements**:
- Verify `db_drop()` compiles without errors.
- Verify `db_drop()` returns `"Dropped database at {dbname}"` with the correct database name.
- Verify the `open_config()` call is still present (verification step preserved).
- Test with SQLite driver (path is used, not `cfg.dbname` — but the clone still occurs).
- Test with server drivers (PostgreSQL, MySQL, MariaDB) — the `dbname` value is preserved.

### Alternative 2: Use the returned `Database` handle (same pattern as `db_create()`)

```rust
let db = Database::open_config(cfg, dir)?;
Ok(format!("Dropped database at {}", db.config().dbname))
```

**Ownership and borrowing implications**:
- `Database::open_config(cfg, dir)` moves `cfg` and returns a `Database` handle.
- The `Database` struct internally stores `cfg: DatabaseConfig` (see `compiler/src/ndb.rs:269`).
- `db.config()` returns `&DatabaseConfig`, granting read access to `dbname`.
- No need for an explicit clone; the handle retains the config.

**Runtime behaviour**:
- `db` is used only for `db.config().dbname`; other `db` methods are not called.
- The `Database` handle would otherwise be dropped at end of scope — same as the `let _ =` pattern but with the value extracted.
- The return message correctly reports the database name.

**Compatibility risks**:
- None. The `Database` struct and `config()` method already exist; this alternative merely extracts the previously-discarded value.
- No change to function signature or public API.

**Performance or allocation impact**:
- Zero additional allocations beyond what `Database::open_config()` already performs.
- The `db` variable is dropped at end of scope; its destructor runs as normal.
- No runtime overhead compared to the original defective code (which failed to compile).

**Regression-test requirements**:
- Verify `db_drop()` compiles without errors.
- Verify `db_drop()` returns `"Dropped database at {dbname}"` with the correct database name.
- Verify the `open_config()` call succeeds or is handled gracefully (per existing comment intent).
- Test that the `Database` handle is properly dropped after the function returns.

### Alternative 3: Remove the post-drop `open_config()` call entirely

```rust
// Drop the database via maintenance client.
// let _ = Database::open_config(cfg, dir);  // removed
Ok(format!("Dropped database at {}", cfg.dbname))  // would still error — cfg moved by... wait, no, if we remove the move
```

**Ownership and borrowing implications**:
- If `Database::open_config(cfg, dir)` is removed, `cfg` is never moved.
- `cfg.dbname` remains accessible on the following line.
- However, the `let _ = ...` discarding of the result is also removed.

**Runtime behaviour**:
- The database is dropped via `drop_database_via_maintenance(&cfg, dir)?;` only.
- No verification step that the database no longer exists.
- The return message `"Dropped database at {dbname}"` works correctly.

**Compatibility risks**:
- Removes the verification step documented in the comment (lines 1335–1337).
- May be acceptable if the verification is redundant, but it changes the function's documented behaviour.

**Performance or allocation impact**:
- Minor: one fewer function call per `db_drop()` invocation.

**Regression-test requirements**:
- Verify `db_drop()` compiles and runs correctly.
- Verify the post-drop verification step is no longer performed.
- May require updating the function comment to reflect the removed step.

## 3. Recommended Minimal Correction

**Recommendation**: **Alternative 1** — Preserve `cfg.dbname` before moving `cfg`.

**Rationale**:
1. **Smallest semantically correct solution**: The fix introduces a single `clone()` and a renamed variable, preserving the exact intent of the function: report `"Dropped database at {dbname}"` regardless of the post-drop verification outcome.
2. **Preserves the verification step**: The `Database::open_config(cfg, dir)` call remains in place, maintaining the documented behaviour that its success/failure is "acceptable either way for the drop operation."
3. **Minimal code change**: Two lines added, one line modified. The fix is contained within the `db_drop()` function and does not affect other functions or the public API.
4. **Consistent with `DatabaseConfig::clone`**: `DatabaseConfig` derives `Clone` (line 89: `#[derive(Debug, Clone, PartialEq)]`), so the clone is idiomatic Rust.
5. **Lowest risk**: No changes to function signatures, no API surface changes, no driver behaviour modifications. The only risk is the negligible allocation of cloning a `String`.

**Proposed source diff** (illustrative only — not applied):

```diff
--- a/compiler/src/ndb.rs
+++ b/compiler/src/ndb.rs
@@ -1334,7 +1334,9 @@ pub fn db_drop(dir: &Path) -> NdbResult<String> {
             // 1. Drop the database via a maintenance client connection before
             //    attempting to open a config connection to it.
             drop_database_via_maintenance(&cfg, dir)?;
-            // 2. Open the config connection (the database has been dropped;
+            let dbname = cfg.dbname.clone();
+            // 2. Open the config connection (the database has been dropped;
+            //                this step may succeed if the target database no longer exists,
+            //                or may fail — either outcome is acceptable for the drop operation).
             let _ = Database::open_config(cfg, dir);
-            Ok(format!("Dropped database at {}", cfg.dbname))
+            Ok(format!("Dropped database at {}", dbname))
         }
     }
 }
```

## 4. Files That Would Need Modification

| File | Change Type | Description |
|---|---|---|
| `compiler/src/ndb.rs` | Edit (3 lines) | `db_drop()` function: save `cfg.dbname` before `open_config()` move; use saved value in return message |
| No other files | N/A | The fix is contained within `db_drop()` only. `DatabaseConfig::clone` is already derived. `Database::open_config()` signature is unchanged. |

## 5. Regression-Test Plan

| Test | Description | Expected | Notes |
|---|---|---|---|
| **Compile test** | `cargo check --lib` or `cargo build` | Compiles without `E0382` | Verify the ownership error is resolved |
| **Unit test — db_drop return message** | Execute `db_drop()` with a test `nxl.toml` containing `dbname = "test_db"` | Returns `Ok("Dropped database at test_db")` | SQLite driver (no server required) |
| **Unit test — db_drop with server driver config** | Execute `db_drop()` with a test `nxl.toml` containing `driver = "postgres"`, `dbname = "integration_tests"` | Returns `Ok("Dropped database at integration_tests")` | Compiles; runtime requires server |
| **Verify open_config call preserved** | Inspect `db_drop()` source | `Database::open_config(cfg, dir)` call still present | Confirms verification step is maintained |
| **Clone correctness** | `cfg.dbname.clone()` produces equivalent `String` | `dbname` equals original `cfg.dbname` | `DatabaseConfig` derives `Clone`; trivial verification |
| **No regression in db_create()** | `cargo check` still passes for `db_create()` | `db_create()` compilation unchanged | Confirms fix is isolated to `db_drop()` |

**Which tests can run locally**: All compile-time tests; runtime server tests require Docker/database services.

**Which tests require live server services**: None directly; the `db_drop()` fix is a compile-time ownership correction. Runtime verification would require PostgreSQL 16, MySQL 8, and MariaDB 11 service containers.

## 6. Compatibility and Security Considerations

| Consideration | Assessment |
|---|---|
| **API compatibility** | None. Function signature `pub fn db_drop(dir: &Path) -> NdbResult<String>` is unchanged. |
| **Behaviour compatibility** | The return message `"Dropped database at {dbname}"` is preserved exactly. The `open_config()` verification step remains in place. |
| **Security** | No new dependencies, no environment variable changes, no credential exposure. The `cfg.dbname` value is a test configuration string (e.g., `"test_db"`), not a secret. |
| **Driver behaviour** | No driver-specific SQL or connection assumptions are changed. The `drop_database_via_maintenance(&cfg, dir)?;` call is unchanged. |
| **Idempotency** | The function remains idempotent: same input yields same output message, regardless of `open_config()` outcome. |
| **Rollback** | No rollback mechanism is affected. The fix is a local ownership correction with no persistent state change. |

## 7. Risks and Rollback Considerations

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| **Clone overhead** | Very low | Negligible (one `String` clone) | Acceptable; `DatabaseConfig` already derives `Clone` |
| **Accidental behaviour change** | Very low | Low (return message preserved; `open_config()` still called) | Code review confirms semantic equivalence |
| **Accidental removal of `open_config()`** | Low | Medium (verification step lost) | Fix is additive (save + rename); does not remove existing lines |
| **Interaction with `ConnectionPool`** | Very low | Low | `db_drop()` is unrelated to pool operations; no shared state |
| **Interaction with other `db_*` functions** | Very low | Low | Only `db_drop()` is modified; `db_create()`, `migrate()`, etc. untouched |

**Rollback**: If the owner does not authorize the fix, the existing (defective) code remains. The workflow continues to fail at compilation, and the status quo is preserved. No backward incompatibility is introduced since the fix corrects a compilation error without changing the public API.

## 8. Stop Condition

Remediation proposal complete. The recommended minimal correction (Alternative 1) is documented with source diff, regression-test plan, compatibility analysis, and risk assessment. No source files have been modified. The proposal awaits explicit owner authorisation for implementation.

**Await explicit owner approval before implementing any correction.**

---
**No production-readiness or P2-A acceptance claim is authorised by this remediation proposal.**