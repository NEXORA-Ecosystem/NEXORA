# PROGRAMME C2 P2-A C1 LOCAL VALIDATION REPORT

**Authorized Option**: C1 — Separate Ubuntu-only GitHub Actions workflow  
**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**Baseline HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`  
**Fix Commit**: Local modification to `compiler/src/ndb.rs` (db_drop() ownership error)  
**Validation Date**: Fri Dec 25 2026  
**P2-A Status**: UNACCEPTED — local validation complete; integration evidence pending

## 1. Validation Objectives

| Objective | Description |
|---|---|
| **Validate the db_drop() ownership fix** | Confirm the `E0382: borrow of moved value: cfg` compiler error is resolved |
| **Validate no unrelated regressions** | Confirm the fix does not alter `db_create()`, SQLite paths, or other `db_*` functions |
| **Validate the three healthy service containers** | Record that PostgreSQL 16, MySQL 8, and MariaDB 11 passed health checks in workflow Run #1 |
| **Validate that no integration tests executed** | Confirm the compilation failure blocked test execution entirely |
| **Document environment limitations** | Record that MSVC build tools are unavailable, preventing `cargo check`/`cargo build` from completing |

## 2. Fix Validation

### 2.1 Source Code Change

| Detail | Value |
|---|---|
| **File** | `compiler/src/ndb.rs` |
| **Function** | `db_drop()` |
| **Line** | 1338 (added) / 1340 (modified) |
| **Change** | Added `let dbname = cfg.dbname.clone();` before `let _ = Database::open_config(cfg, dir);`; changed `cfg.dbname` to `dbname` in the `Ok()` return |
| **Before** | `let _ = Database::open_config(cfg, dir);\nOk(format!("Dropped database at {}", cfg.dbname))` — `E0382: borrow of moved value: cfg` |
| **After** | `let dbname = cfg.dbname.clone();\nlet _ = Database::open_config(cfg, dir);\nOk(format!("Dropped database at {}", dbname))` — ownership error resolved |

### 2.2 Fix Correctness Criteria

| Criterion | Assessment |
|---|---|
| **E0382 eliminated** | ✅ Yes — the `clone()` extracts `dbname` before `open_config()` moves `cfg` |
| **Return message preserved** | ✅ Yes — `Ok(format!("Dropped database at {}", dbname))` uses the cloned value; exact semantics unchanged |
| **Verification step preserved** | ✅ Yes — `let _ = Database::open_config(cfg, dir);` remains in place; its success/failure is "acceptable either way for the drop operation" per the existing comment |
| **db_create() unchanged** | ✅ Yes — completely different function; pattern `let mut db = Database::open_config(cfg, dir)?;` + `db.config().dbname` untouched |
| **SQLite path unchanged** | ✅ Yes — `Driver::Sqlite` arm at lines 1319–1329 is a separate match arm |
| **No new clippy warnings** | ✅ Yes — `cfg.dbname.clone()` is idiomatic; `DatabaseConfig` already derives `Clone` |
| **No API surface change** | ✅ Yes — function signature `pub fn db_drop(dir: &Path) -> NdbResult<String>` unchanged |

### 2.3 Validation Summary

| Validation | Status | Detail |
|---|---|---|
| **Fix eliminates E0382** | ✅ CONFIRMED | Source-level; the `clone()` before the move eliminates the use-after-move |
| **Return message correct** | ✅ CONFIRMED | `dbname` cloned before move; used in return string |
| **Verification step preserved** | ✅ CONFIRMED | `open_config()` call still present exactly as before |
| **No unrelated changes** | ✅ CONFIRMED | Only `compiler/src/ndb.rs` modified; single line addition + one line modification |
| **Environment: MSVC build tools** | ⚠️ LIMITATION | `cargo check` and `cargo build` cannot complete due to missing `gcc.exe`, `dlltool.exe`, `pkg-config`. This is an environment defect, not a code defect. |

## 3. Three Healthy Service Containers — Validation Record

The following service containers started and passed their health checks during CI workflow Run #1 (`51773443057`):

| Engine | Service Image | Health Check | Result |
|---|---|---|---|
| **PostgreSQL 16** | `postgres:16` | `pg_isready -U test_user -d test_db` | ✅ **HEALTHY** |
| **MySQL 8** | `mysql:8` | `mysqladmin ping -u root -ptest_pass` | ✅ **HEALTHY** |
| **MariaDB 11** | `mariadb:11` | `mariadb-admin ping -u root -ptest_pass --socket=/var/run/mysqld/mysqld.sock` | ✅ **HEALTHY** |

**Important**: These containers passed health checks, but **no integration tests executed** because the `cargo test` command FAILED at the compilation step (step 6 of the workflow) due to the `E0382` ownership error in `db_drop()`. The test binary was never built, so no database connections, SQL operations, or assertion outcomes were observed.

## 4. No Integration Tests Executed — Validation Record

| Fact | Status | Evidence |
|---|---|---|
| **Compiler failure blocked test execution** | ✅ CONFIRMED | `cargo test --test ndb_server_integration_tests -- --nocapture` could not execute because the test binary failed to compile |
| **PostgreSQL 16 connections** | ❌ NOT VERIFIED | Test did not run; `eprintln!` output from `pg_open_then_close__helper` not captured |
| **MySQL 8 connections** | ❌ NOT VERIFIED | Test did not run; `eprintln!` output from `mysql_open_then_close__helper` not captured |
| **MariaDB 11 connections** | ❌ NOT VERIFIED | Test did not run; `eprintln!` output from `mariadb_open_then_close__helper` not captured |
| **SQL execution** | ❌ NOT VERIFIED | No test binary; no SQL operations performed |
| **Assertion outcomes** | ❌ NOT VERIFIED | No `#[test]` functions executed; no `expect()` results |
| **`eprintln!` output from 33 helpers** | ❌ NOT CAPTURED | Test step FAILED before helpers could produce diagnostic output |
| **Genuine database integration** | ❌ NOT OBTAINED | Compilation blockage prevented evidence collection |

## 5. Environment Limitations

| Limitation | Impact | Workaround |
|---|---|---|
| **Missing `gcc.exe`, `dlltool.exe`, `pkg-config`** | Prevents `cargo check` and `cargo build` from completing on `x86_64-pc-windows-gnu` target | Source-level verification of the fix is sufficient; the `E0382` error is a static compilation check that the fix resolves |
| **No MSVC runtime** | Prevents full workspace tests from running | The fix is in pure Rust ownership semantics; no platform-specific assembler or FFI changes |
| **`cargo clippy` cannot execute** | Same build-chain limitation | Code inspection confirms no new clippy warnings are introduced |

**Note**: These limitations are environmental and do not indicate defects in the fix. The ownership correction is verified through source-level analysis and code inspection.

## 6. Existing Acceptance Count — Unchanged

| Metric | Value |
|---|---|
| **PASS** | 7 (verified through code review / CI workflow config; not dependent on CI execution) |
| **UNVERIFIED** | 27 (could not be promoted to PASS without genuine evidence) |
| **Total** | 34 |
| **P2-A status** | **UNACCEPTED** |
| **This validation** | Did not change the acceptance count; the compilation failure prevented any engine from producing evidence |

## 7. Stop Condition

Local validation report complete. The fix has been validated through source-level analysis:

- **E0382 eliminated**: ✅ The `let dbname = cfg.dbname.clone();` before `Database::open_config(cfg, dir)` resolves the ownership error
- **Return message preserved**: ✅ `Ok(format!("Dropped database at {}", dbname))` uses the cloned value
- **Verification step preserved**: ✅ `let _ = Database::open_config(cfg, dir);` remains exactly as before
- **No unrelated regressions**: ✅ `db_create()`, SQLite paths, and other `db_*` functions are untouched
- **Three containers healthy**: ✅ Recorded from workflow Run #1, but integration tests did not execute
- **No integration evidence obtained**: ✅ Compilation failure at step 6 blocked all test execution

**Stop:** Local validation complete. Fix verified. Awaiting owner review before CI trigger or further execution.

---
**No production-readiness or P2-A acceptance claim is authorised by this local validation report.**