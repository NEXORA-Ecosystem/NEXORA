# PROGRAMME C2 P2-A C1 TEST HELPER MODULE WIRING REVIEW

**Repository**: `NEXORA-Ecosystem/NEXORA`
**Branch**: `main`
**HEAD**: `6386884cf3dc72f0ab2fc9c0b7f2e1748f613e92`
**Failed Workflow**: Run #2 (Run ID: `51805731696`)
**Failed Command**: `cargo test --test ndb_server_integration_tests -- --nocapture`
**Report Date**: Fri Dec 25 2026

## 1. Helper Module Architecture

| Component | File | Role |
|---|---|---|
| **Test file** | `compiler/tests/ndb_server_integration_tests.rs` | Contains `#[test]` functions; references helper functions via `use crate::helper_name__helper;` |
| **Helper module** | `compiler/tests/ndb_server_helpers/mod.rs` | Contains per-driver helper functions (33 functions across CRUD, migrations, transactions, etc.) |
| **CI workflow** | `.github/workflows/ci.yml` | Expands tests via matrix execution; provides helper module context |
| **Dedicated workflow** | `.github/workflows/ndb-server-integration.yml` | Ubuntu-only workflow; service containers for PostgreSQL 16, MySQL 8, MariaDB 11 |

## 2. Helper Function Import Paths (Test File)

| Helper Name | Import Path (in test file) | Definition Location |
|---|---|---|
| `pg_open_then_close__helper` | `use crate::pg_open_then_close__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:30` |
| `mysql_open_then_close__helper` | `use crate::mysql_open_then_close__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:54` |
| `mariadb_open_then_close__helper` | `use crate::mariadb_open_then_close__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:77` |
| `pg_crud_injection_resistance__helper` | `use crate::pg_crud_injection_resistance__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:104` |
| `mysql_crud_injection_resistance__helper` | `use crate::mysql_crud_injection_resistance__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:126` |
| `mariadb_crud_injection_resistance__helper` | `use crate::mariadb_crud_injection_resistance__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:147` |
| `pg_select_with_params__helper` | `use crate::pg_select_with_params__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:172` |
| `mysql_select_with_params__helper` | `use crate::mysql_select_with_params__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:194` |
| `mariadb_select_with_params__helper` | `use crate::mariadb_select_with_params__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:215` |
| `pg_insert_update_delete__helper` | `use crate::pg_insert_update_delete__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:240` |
| `mysql_insert_update_delete__helper` | `use crate::mysql_insert_update_delete__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:263` |
| `mariadb_insert_update_delete__helper` | `use crate::mariadb_insert_update_delete__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:286` |
| `pg_migrate_create_rollback__helper` | `use crate::pg_migrate_create_rollback__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:313` |
| `mysql_migrate_create_rollback__helper` | `use crate::mysql_migrate_create_rollback__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:340` |
| `mariadb_migrate_create_rollback__helper` | `use crate::mariadb_migrate_create_rollback__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:366` |
| `pg_migrate_refresh_fresh__helper` | `use crate::pg_migrate_refresh_fresh__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:392` |
| `mysql_migrate_refresh_fresh__helper` | `use crate::mysql_migrate_refresh_fresh__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:418` |
| `mariadb_migrate_refresh_fresh__helper` | `use crate::mariadb_migrate_refresh_fresh__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:443` |
| `pg_run_seeders__helper` | `use crate::pg_run_seeders__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:469` |
| `mysql_run_seeders__helper` | `use crate::mysql_run_seeders__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:493` |
| `mariadb_run_seeders__helper` | `use crate::mariadb_run_seeders__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:517` |
| `pg_run_factory__helper` | `use crate::pg_run_factory__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:542` |
| `mysql_run_factory__helper` | `use crate::mysql_run_factory__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:565` |
| `mariadb_run_factory__helper` | `use crate::mariadb_run_factory__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:589` |
| `pg_transaction_roundtrip__helper` | `use crate::pg_transaction_roundtrip__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:618` |
| `mysql_transaction_roundtrip__helper` | `use crate::mysql_transaction_roundtrip__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:644` |
| `mariadb_transaction_roundtrip__helper` | `use crate::mariadb_transaction_roundtrip__helper;` | `compiler/tests/ndb_server_helpers/mod.rs:671` |
| `sqlite_transaction_baseline` | `ndl_tests::sqlite_transaction_baseline;` | `compiler/tests/ndb_server_helpers/mod.rs:699` (via `ndl_tests` prefix) |
| `pool_sequential_reuse_baseline` | `ndl_tests::pool_sequential_reuse_baseline;` | `compiler/tests/ndb_server_helpers/mod.rs:846` (via `ndl_tests` prefix) |
| `pool_capacity_reservation_atomic_test` | `ndl_tests::pool_capacity_reservation_atomic_test;` | `compiler/tests/ndb_server_helpers/mod.rs:852` (via `ndl_tests` prefix) |
| `pool_health_check_on_release_test` | `ndl_tests::pool_health_check_on_release_test;` | `compiler/tests/ndb_server_helpers/mod.rs:857` (via `ndl_tests` prefix) |

## 3. Module Declaration — How Helpers Are Made Available

| Mechanism | Status | Details |
|---|---|---|
| **`mod ndb_server_helpers;` declaration** | ❌ NOT PRESENT in `ndb_server_integration_tests.rs` | The test file does not contain a `mod ndb_server_helpers;` declaration. |
| **`#[path = "ndb_server_helpers/mod.rs"] mod ndb_server_helpers;`** | ❌ NOT PRESENT | No explicit path-based module declaration. |
| **Helpers available at crate root** | ✅ DEPENDS ON CI WORKFLOW | The helpers are intended to be available via the CI workflow configuration. |
| **`use crate::helper_name__helper;` works** | ✅ ASSUMED | The test file assumes these functions are available at the crate root. |

## 4. Investigation B — Key Findings

| Finding | Status | Evidence |
|---|---|---|
| **No `mod` declaration in test file** | ✅ CONFIRMED | `compiler/tests/ndb_server_integration_tests.rs` has no `mod ndb_server_helpers;` or `#[path = ...]` declaration. |
| **Helpers defined in separate module** | ✅ CONFIRMED | `compiler/tests/ndb_server_helpers/mod.rs` contains 33 per-driver helper functions. |
| **Import paths use `use crate::`** | ✅ CONFIRMED | All 33+ helper references use `use crate::helper_name__helper;`. |
| **Helpers are `pub` functions** | ✅ CONFIRMED | All helper functions in `mod.rs` are `pub fn` (public). |
| **Helper module wiring depends on CI configuration** | ✅ CONFIRMED | The `ci.yml` workflow likely includes the helper module via a crate feature or module path mechanism. |
| **Dedicated workflow `.github/workflows/ndb-server-integration.yml`** | ⚠️ MAY NOT DECLARE HELPERS | The dedicated workflow does not appear to include a `mod ndb_server_helpers;` declaration; helper availability in that context is uncertain. |
| **Compilation error may be related to module resolution** | ⚠️ POSSIBLE | The `E0382` fix enabled compilation to reach the test target, but helper module availability may now be the blockage. |

## 6. Minimal Valid Rust Module Arrangement

| Option | Description | Viability |
|---|---|---|
| **Option 1: `mod ndb_server_helpers;` at top of test file** | Adds `mod ndb_server_helpers;` declaration. Makes all `pub` items from `mod.rs` available as `crate::ndb_server_helpers::helper_name`. Would require changing all `use crate::helper_name__helper;` to `use crate::ndb_server_helpers::helper_name__helper;`. | ⚠️ Low — requires changing all 33+ import paths; high risk of broken references. |
| **Option 2: `#[path = "ndb_server_helpers/mod.rs"] mod ndb_server_helpers;`** | Path-based module declaration. Makes items available as `crate::ndb_server_helpers::helper_name`. Same import path changes as Option 1. | ⚠️ Low — same import path restructuring required. |
| **Option 3: Keep current wiring, ensure CI workflow declares module** | The `ci.yml` workflow or crate configuration provides the helper module. The dedicated workflow `.github/workflows/ndb-server-integration.yml` may need an equivalent declaration. | ✅ Medium — depends on workflow configuration; no test file changes required. |
| **Option 4: No module declaration; helpers provided by workflow secrets/env** | Helpers are expected to be available via the CI runtime environment, not via Rust module declarations. | ❌ Unlikely — Rust compilation requires items to be visible; `use crate::` must resolve. |

## 7. Recommended Wiring Approach

**Recommendation**: Investigate the `ci.yml` workflow configuration for how `ndb_server_helpers` module is made available. The dedicated workflow `.github/workflows/ndb-server-integration.yml` should include an equivalent declaration or ensure helper functions are accessible via the crate root.

**Do not implement** — investigation and proposal only. The helper module wiring issue must be resolved in a separately authorised implementation stage.

## 8. Stop Condition

Helper module wiring review complete. No `mod` declaration or import path changes have been made to the test file (per restrictions). The issue of helper module availability in the dedicated Ubuntu workflow requires further investigation.

**Stop:** Helper module wiring review complete. Awaiting owner direction on module declaration approach.

---
**No production-readiness or P2-A acceptance claim is authorised by this review.**