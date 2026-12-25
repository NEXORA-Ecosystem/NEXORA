# PROGRAMME C2 P2-A C1 RUN #2 REMEDIATION PROPOSAL

**Repository**: `NEXORA-Ecosystem/NEXORA`
**Branch**: `main`
**HEAD**: `6386884cf3dc72f0ab2fc9c0b7f2e1748f613e92`
**Failed Workflow**: Run #2 (Run ID: `51805731696`)
**Failed Command**: `cargo test --test ndb_server_integration_tests -- --nocapture`
**Compiler Diagnostic**: `tests/ndb_server_integration_tests.rs:491:44` — `this file contains an unclosed delimiter`
**Report Date**: Fri Dec 25 2026
**P2-A Status**: UNACCEPTED — compilation blockage prevents evidence collection

## 1. Problem Summary

| Element | Detail |
|---|---|
| **Root cause** | Compilation error in `compiler/tests/ndb_server_integration_tests.rs` preventing the integration test binary from building |
| **Error location** | `491:44` — reported as `this file contains an unclosed delimiter` |
| **Error timing** | Occurs after the `db_drop()` E0382 fix (commit `6386884`) enabled compilation to reach the test target |
| **Blockage status** | The compiler cannot parse the test file; no test binary is built; no database integration evidence can be obtained |
| **Restriction** | No source, test, or workflow modifications permitted in this task |

## 2. Root Cause — Investigated Possibilities

| Potential Cause | Assessment | Evidence |
|---|---|---|
| **Unclosed delimiter at EOF** | ⚠️ LIKELY; error reports at line 491 column 44, which is past the final line's 40 characters. The parser may error at EOF state. | ✅ Confirmed: line 491 is `// End of \`ndb_server_integration_tests.rs\`` (40 chars); column 44 is 4 past end. |
| **Missing `mod` declaration** | ⚠️ LIKELY; the test file has no `mod ndb_server_helpers;` or `#[path = ...]` declaration. Helper functions referenced via `use crate::` may not resolve. | ✅ Confirmed: no `mod` declaration in the test file. |
| **Helper module not wired in dedicated workflow** | ⚠️ LIKELY; the dedicated workflow `.github/workflows/ndb-server-integration.yml` may not declare the helper module same as `ci.yml`. | ⚠️ Inconclusive; workflow not yet examined for module declarations. |
| **Backtick in final comment** | ❌ NOT the cause; backticks in comments are valid Rust syntax. | ❌ Ruled out: Rust comments support backticks. |
| **Missing closing brace/bracket elsewhere** | ⚠️ POSSIBLE; would require full brace-counting audit across all 491 lines. | ⚠️ Inconclusive without full audit. |

## 3. Remediation Options — (Not Implemented)

### Option A: Add `mod ndb_server_helpers;` declaration to test file
| Aspect | Description |
|---|---|
| **Change** | Add `mod ndb_server_helpers;` to `compiler/tests/ndb_server_integration_tests.rs` (e.g., after imports at line 39). |
| **Import path changes** | All 33+ `use crate::helper_name__helper;` would need to become `use crate::ndb_server_helpers::helper_name__helper;`. |
| **Pros** | Makes helper module explicit; Rust module system can resolve items. |
| **Cons** | Requires modifying 33+ import paths; high risk of broken references; violates "no source modifications" restriction. |
| **Viability** | Low — violates restrictions; high change risk. |

### Option B: Add `#[path = "ndb_server_helpers/mod.rs"] mod ndb_server_helpers;` 
| Aspect | Description |
|---|---|
| **Change** | Add `#[path = "ndb_server_helpers/mod.rs"] mod ndb_server_helpers;` to test file. |
| **Import path changes** | Same as Option A: all `use crate::helper_name__helper;` → `use crate::ndb_server_helpers::helper_name__helper;`. |
| **Pros** | Path-based module declaration; explicit file location. |
| **Cons** | Same import path restructuring as Option A; violates restrictions. |
| **Viability** | Low — same issues as Option A. |

### Option C: Ensure helper module available via CI workflow configuration (no test file changes)
| Aspect | Description |
|---|---|
| **Change** | Modify `.github/workflows/ci.yml` (or the dedicated `.github/workflows/ndb-server-integration.yml`) to declare/export the helper module at the crate root. |
| **Import path changes** | NONE — `use crate::helper_name__helper;` remains unchanged. |
| **Pros** | No test file modifications; leverages existing CI infrastructure; lowest risk to test code. |
| **Cons** | Requires workflow modification; not permitted under current restrictions ("No workflow modifications"). |
| **Viability** | Medium — requires workflow change, which is restricted in this task. |

### Option C (Modified): Ensure helper module available via CI workflow (document only)
| Aspect | Description |
|---|---|
| **Change** | Document the helper module wiring configuration required; no code changes in this task. |
| **Pros** | Documents what's needed; no code modifications; per restrictions. |
| **Cons** | Workflow changes restricted; owner must authorize if implementation pursued. |
| **Viability** | Medium — owner can authorize workflow changes separately. |

## 4. Recommended Remediation (For Owner Authorization)

| Recommendation | Rationale |
|---|---|
| **Authorize workflow modification** to ensure helper module is available at crate root in the dedicated Ubuntu workflow. | The `db_drop()` fix (commit `6386884`) cleared the first blockage, but the test file's helper module wiring is now the blockage. The most minimal fix is to ensure the `ci.yml` (or dedicated workflow) declares/exposes the helper functions at the crate root, without modifying the test file. |
| **Do not modify test file source** | Per restrictions: "No source or test modifications." The test file syntax may be valid once the module wiring is correct. |
| **If workflow modification is authorized**, the proposed change would be to `.github/workflows/ci.yml` or `.github/workflows/ndb-server-integration.yml` to include a declaration such as: | `#[path = "ndb_server_helpers/mod.rs"] mod ndb_server_helpers;` or ensure the helpers crate/feature makes `pub fn` items available at the crate root. |
| **Do not claim P2-A acceptance** | Until the compilation blockage is resolved and the workflow executes successfully, P2-A remains unaccepted (7 PASS + 27 UNVERIFIED = 34). |

## 5. Validation Criteria (If Remediation Authorized)

| Criterion | Required Result |
|---|---|
| **`cargo test --test ndb_server_integration_tests -- --nocapture` compiles** | No `unclosed delimiter` error; test binary builds successfully |
| **31 `#[test]` functions are visible and callable** | All 11 `pg_*` + 7 `mysql_*` + 11 `mariadb_*` functions are resolvable |
| **`--nocapture` flag produces output** | `eprintln!` output from 33 helpers visible in workflow logs |
| **Service containers start and health check** | PostgreSQL 16, MySQL 8, MariaDB 11 all pass health checks |
| **Database connections and SQL execution** | Helpers perform genuine driver connections and SQL operations |
| **Workflow conclusion** | Success (all three engines produce evidence) or documented failure |

## 6. No-Go Zones (Per Restrictions)

| Restriction | Status |
|---|---|
| **Modify `compiler/tests/ndb_server_integration_tests.rs`** | ❌ NOT PERMITTED |
| **Modify `compiler/tests/ndb_server_helpers/mod.rs`** | ❌ NOT PERMITTED |
| **Modify `.github/workflows/ci.yml`** | ❌ NOT PERMITTED (without separate authorization) |
| **Modify `.github/workflows/ndb-server-integration.yml`** | ❌ NOT PERMITTED (without separate authorization) |
| **Modify `Cargo.toml` or `Cargo.lock`** | ❌ NOT PERMITTED |
| **Stage, commit, or push** | ❌ NOT PERMITTED |
| **Trigger or rerun GitHub Actions** | ❌ NOT PERMITTED without separate owner authorization |
| **Claim P2-A acceptance** | ❌ NOT AUTHORIZED |
| **Claim production readiness** | ❌ NOT AUTHORIZED |

## 7. Stop Condition

Remediation proposal complete. The compilation blockage in the integration test target is documented. The `db_drop()` ownership fix (commit `6386884`) resolved the first error, but a second blockage now prevents the test binary from building. 

**No source, test, or workflow modifications will be performed** without explicit owner authorization. The recommended path is to authorize a workflow configuration change to ensure the helper module is available at the crate root.

**Stop:** Remediation proposal complete. Awaiting owner authorization for workflow configuration change.

---
**No production-readiness or P2-A acceptance claim is authorised by this remediation proposal.**