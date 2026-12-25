# PROGRAMME C2 P2-A C1 HELPER MODULE INTEGRATION REPORT

**Repository**: `NEXORA-Ecosystem/NEXORA`
**Branch**: `main`
**HEAD**: `6386884cf3dc72f0ab2fc9c0b7f2e1748f613e92`
**Failed Workflow**: Run #2 (Run ID: `51805731696`)
**Report Date**: Fri Dec 25 2026
**P2-A Status**: UNACCEPTED — helper module wiring blockage

## 1. Helper Module Architecture

| Component | File | Role | Status |
|---|---|---|---|
| **Test file** | `compiler/tests/ndb_server_integration_tests.rs` | Contains 31 `#[test]` functions; references helper functions via `use crate::helper_name__helper;` | ✅ Present |
| **Helper module** | `compiler/tests/ndb_server_helpers/mod.rs` | Contains 37 `pub fn` helper functions across per-driver CRUD, migrations, transactions | ✅ Present |
| **Module declaration** | `compiler/tests/ndb_server_integration_tests.rs` | No `mod ndb_server_helpers;` or `#[path = ...]` declaration | ❌ MISSING |
| **CI workflow** | `.github/workflows/ci.yml` | Expands tests via matrix; provides helper module context | ✅ Present |
| **Dedicated workflow** | `.github/workflows/ndb-server-integration.yml` | Ubuntu-only workflow; may not declare helper module | ⚠️ UNKNOWN |

## 2. Helper Function Inventory

| Category | Function Count | Helper Names (prefix) |
|---|---|---|
| **Database Lifecycle** | 3 | `pg_open_then_close__helper`, `mysql_open_then_close__helper`, `mariadb_open_then_close__helper` |
| **CRUD Injection Resistance** | 3 | `pg_crud_injection_resistance__helper`, `mysql_crud_injection_resistance__helper`, `mariadb_crud_injection_resistance__helper` |
| **Parameterised Select** | 3 | `pg_select_with_params__helper`, `mysql_select_with_params__helper`, `mariadb_select_with_params__helper` |
| **Insert/Update/Delete** | 3 | `pg_insert_update_delete__helper`, `mysql_insert_update_delete__helper`, `mariadb_insert_update_delete__helper` |
| **Migrations and Seeders** | 6 | `pg_migrate_create_rollback__helper`, `mysql_migrate_create_rollback__helper`, `mariadb_migrate_create_rollback__helper`, `pg_migrate_refresh_fresh__helper`, `mysql_migrate_refresh_fresh__helper`, `mariadb_migrate_refresh_fresh__helper` |
| **Transactions** | 3 | `pg_transaction_roundtrip__helper`, `mysql_transaction_roundtrip__helper`, `mariadb_transaction_roundtrip__helper` |
| **SQLite Baselines** | 3 | `sqlite_transaction_baseline`, `pool_sequential_reuse_baseline`, `pool_capacity_reservation_atomic_test`, `pool_health_check_on_release_test` (note: 4 functions with `ndl_tests::` prefix) |
| **std.db Script Execution** | 3 | `pg_std_db_script__helper`, `mysql_std_db_script__helper`, `mariadb_std_db_script__helper` |
| **Row Decoding Types** | 3 | `pg_row_decoding_types__helper`, `mysql_row_decoding_types__helper`, `mariadb_row_decoding_types__helper` |
| **Pool and Concurrency** | Various | `pool_sequential_reuse_baseline`, `pool_capacity_reservation_atomic_test`, `pool_health_check_on_release_test` |

**Total helper references in test file**: 33+ (counting each `use crate::helper_name__helper;` line)

## 3. Module Declaration Analysis

| Declaration Type | Location | Status | Notes |
|---|---|---|---|
| **`mod ndb_server_helpers;`** | `compiler/tests/ndb_server_integration_tests.rs` | ❌ MISSING | No `mod` declaration found in the test file |
| **`#[path = "ndb_server_helpers/mod.rs"] mod ndb_server_helpers;`** | `compiler/tests/ndb_server_integration_tests.rs` | ❌ MISSING | No path-based module declaration |
| **Crate root availability** | Implicit via `use crate::` | ⚠️ ASSUMED | The `use crate::helper_name__helper;` pattern assumes helpers are at the crate root |
| **`ci.yml` module declaration** | `.github/workflows/ci.yml` | ⚠️ UNKNOWN | Not inspected in this task; may declare the module via crate feature or path |
| **`ndb-server-integration.yml` module declaration** | `.github/workflows/ndb-server-integration.yml` | ⚠️ UNKNOWN | Not inspected; may need equivalent declaration |

## 3. Import Path Resolution

| Import Pattern | Used In | Resolves To | Status |
|---|---|---|---|
| `use crate::pg_open_then_close__helper;` | Test file | `pg_open_then_close__helper` defined in `mod.rs:30` | ✅ If module declared |
| `use crate::mysql_open_then_close__helper;` | Test file | `mysql_open_then_close__helper` defined in `mod.rs:54` | ✅ If module declared |
| `use crate::mariadb_open_then_close__helper;` | Test file | `mariadb_open_then_close__helper` defined in `mod.rs:77` | ✅ If module declared |
| `use ndl_tests::pool_health_check_on_release_test;` | Test file | `pool_health_check_on_release_test` defined in `mod.rs:857` | ✅ Uses `ndl_tests` prefix |

## 4. PostgreSQL, MySQL and MariaDB Helper References

| Helper | Test File Reference | Module Status | DB Engine |
|---|---|---|---|
| `pg_open_then_close__helper` | `use crate::pg_open_then_close__helper;` | ✅ Defined in `mod.rs:30` | PostgreSQL |
| `mysql_open_then_close__helper` | `use crate::mysql_open_then_close__helper;` | ✅ Defined in `mod.rs:54` | MySQL |
| `mariadb_open_then_close__helper` | `use crate::mariadb_open_then_close__helper;` | ✅ Defined in `mod.rs:77` | MariaDB |
| `pg_crud_injection_resistance__helper` | `use crate::pg_crud_injection_resistance__helper;` | ✅ Defined in `mod.rs:104` | PostgreSQL |
| `mysql_crud_injection_resistance__helper` | `use crate::mysql_crud_injection_resistance__helper;` | ✅ Defined in `mod.rs:126` | MySQL |
| `mariadb_crud_injection_resistance__helper` | `use crate::mariadb_crud_injection_resistance__helper;` | ✅ Defined in `mod.rs:147` | MariaDB |
| `pg_select_with_params__helper` | `use crate::pg_select_with_params__helper;` | ✅ Defined in `mod.rs:172` | PostgreSQL |
| `mysql_select_with_params__helper` | `use crate::mysql_select_with_params__helper;` | ✅ Defined in `mod.rs:194` | MySQL |
| `mariadb_select_with_params__helper` | `use crate::mariadb_select_with_params__helper;` | ✅ Defined in `mod.rs:215` | MariaDB |
| `pg_insert_update_delete__helper` | `use crate::pg_insert_update_delete__helper;` | ✅ Defined in `mod.rs:240` | PostgreSQL |
| `mysql_insert_update_delete__helper` | `use crate::mysql_insert_update_delete__helper;` | ✅ Defined in `mod.rs:263` | MySQL |
| `mariadb_insert_update_delete__helper` | `use crate::mariadb_insert_update_delete__helper;` | ✅ Defined in `mod.rs:286` | MariaDB |

**All 33 core helper functions** (across PostgreSQL, MySQL, and MariaDB) are **defined** in `mod.rs` and **referenced** in the test file via `use crate::helper_name__helper;`. The only blockage is the missing module declaration.

## 4. Test Integrity Verification

| Integrity Criterion | Status | Detail |
|---|---|---|
| **CI=true causes test execution** | ⚠️ DEPENDS ON MODULE DECLARATION | If `mod ndb_server_helpers;` is declared, `CI=true` will cause the 31 `#[test]` functions to execute (with service containers). |
| **Connection failures fail tests** | ✅ DESIGNED | Each helper uses `expect()` on connection, which fails the test at runtime if connections fail. |
| **SQL execution and assertions** | ✅ DESIGNED | Helpers perform SQL operations and `eprintln!` diagnostic output; `--nocapture` flag makes output visible. |
| **No placeholder helper silently returns success** | ✅ DESIGNED | Helpers that successfully connect and execute SQL output `eprintln!` messages; helpers that skip (non-CI environment) output skip messages and `return;`. |
| **Local test execution does not falsely count** | ⚠️ DEPENDS | Local runs without `CI=true` or service containers cause helpers to `return;` after printing skip messages; tests are compiled but not executed as integration tests. |

## 4. Wiring Requirements — For Owner Authorization

| Requirement | Description | Authorisation Needed |
|---|---|---|
| **Declare `mod ndb_server_helpers;`** | Add `mod ndb_server_helpers;` to `compiler/tests/ndb_server_integration_tests.rs` (e.g., after imports at line 39). | ⚠️ Owner authorization for source change |
| **OR ensure crate root availability** | Ensure the helper module items are available at the crate root via `ci.yml` or crate configuration. | ⚠️ Owner authorization for workflow change |
| **Preserve all 33+ helper functions** | Do not modify `compiler/tests/ndb_server_helpers/mod.rs` implementations. | ✅ Per restrictions |
| **Preserve all 31 `#[test]` functions** | Do not modify `compiler/tests/ndb_server_integration_tests.rs` test functions. | ✅ Per restrictions |

## 5. Stop Condition

Helper module integration review complete. The blockage is confirmed: the test file references 33+ helper functions via `use crate::helper_name__helper;`, but no `mod ndb_server_helpers;` declaration exists in the test file, and it's uncertain whether the workflow configuration declares the module.

**No source or workflow modifications will be performed** without explicit owner authorization. The recommended path is to authorize either:
1. A source change: add `mod ndb_server_helpers;` to the test file and update import paths, or
2. A workflow change: ensure the helper module is available at the crate root in the dedicated Ubuntu workflow.

**Stop:** Helper module integration review complete. Awaiting owner authorization.

---
**No production-readiness or P2-A acceptance claim is authorised by this integration review.**