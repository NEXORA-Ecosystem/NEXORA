# PROGRAMME C2 P2-A THREE-ENGINE EVIDENCE MATRIX

**Commit**: `4e18cfc631c53154755bb85d8498b675c52a85a8` (GNU target workaround)  
**CI Run #38**: Run ID `51769585513` — conclusion: failure  
**Report Date**: Fri Dec 25 2026  
**Evidence Status**: All items NOT VERIFIED — genuine integration evidence not obtained

## Overview

This matrix records the evidence status for three-engine live database integration verification across PostgreSQL 16, MySQL 8, and MariaDB 11. All evidence items remain **NOT VERIFIED** because CI run #38 failed before any engine could be exercised, and job logs are inaccessible via the GitHub API (403 Forbidden).

The `--nocapture` flag (added in commit `5be41c4`) enables `eprintln!` visibility when CI can execute, but the MSVC toolchain gap prevents `cargo test`/`cargo build` from completing on GitHub runners, so no engine has been exercised with genuine database operations.

The GNU target workaround (`x86_64-pc-windows-gnu`) was applied in commit `4e18cfc` to bypass the `dlltool.exe` missing issue on Windows runners, but CI run #38 still concluded **failure**, indicating the workaround was insufficient or the issue is elsewhere.

## Three-Engine Evidence Matrix

| Evidence | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|
| **Service health** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **Successful connection** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **SQL execution** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **Assertions** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **Genuine CI execution** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |

### Per-Engine Test Discovery (from test binary)

| Metric | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|
| **Tests discovered** | 11 `pg_*` tests | 7 `mysql_*` tests | 11 `mariadb_*` tests |
| **Tests executed** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **Tests passed** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **Tests failed** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |

### Service Configuration (from workflow)

| Engine | Service Image | Port Mapping | Environment Variables |
|---|---|---|---|
| PostgreSQL 16 | `postgres:16` | 5432:5432 | `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` |
| MySQL 8 | `mysql:8` | 3306:3306 | `MYSQL_USER`, `MYSQL_PASSWORD`, `MYSQL_DB` |
| MariaDB 11 | `mariadb:11` | 3307:3306 | `MARIADB_USER`, `MARIADB_PASSWORD`, `MARIADB_DB` |

### Test Helper Details (from 33 per-driver helpers)

- **`expect()` failure semantics**: All 33 helpers use `expect()` patterns; failure behavior unchanged
- **MariaDB port**: 3307 (changed from 3306 to avoid conflict with MySQL 8 port 3306)
- **MySQL port**: 3306
- **PostgreSQL port**: 5432
- **`--nocapture` flag**: Added in commit `5be41c4`; enables `eprintln!` visibility when CI can execute, but CI cannot execute due to environment limitations
- **GNU target workaround**: Added in commit `4e18cfc`; attempts to bypass `dlltool.exe` missing issue on Windows runners, but CI execution still fails

## CI Run Evidence

| Run | Commit | GNU Target | Conclusion | Engine Evidence |
|---|---|---|---|---|
| **#35** | `9664c62` (baseline) | N/A | **failure** | No engine evidence (MSVC gap) |
| **#36** | `11e3eea` (publication) | N/A | **failure** | No engine evidence (MSVC gap; logs inaccessible) |
| **#37** | `5be41c4` (--nocapture) | N/A | **failure** | No engine evidence (MSVC gap; `--nocapture` added but CI cannot execute) |
| **#38** | `4e18cfc` (GNU target) | ✅ Attempted | **failure** | No engine evidence (GNU target workaround insufficient) |

## Key Directives

1. **Do not attribute an Ubuntu failure to an MSVC issue without direct evidence.** The `ndb-server-integration` job runs on `ubuntu-latest`, which does not have the MSVC toolchain gap.

2. **The `--nocapture` flag** enables `eprintln!` output visibility when CI can execute, but cannot overcome the MSVC toolchain gap that prevents `cargo test`/`cargo build` from completing.

3. **The GNU target workaround** (`x86_64-pc-windows-gnu`, added in commit `4e18cfc`) attempts to bypass the `dlltool.exe` missing issue on Windows runners, but CI execution still fails, indicating the issue may be elsewhere or the workaround is insufficient.

4. **All 27 acceptance criteria** classified as UNVERIFIED remain so because genuine integration evidence has not been obtained from any of the three engines.

5. **P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

## Outstanding Technical Blockers

| Blocker | Status | Impact |
|---|---|---|
| MSVC `dlltool.exe` gap on Windows runners | ✅ Confirmed | Affects `windows-latest` runners; GNU target workaround attempted in run #38 but CI still failed |
| GNU target workaround insufficient | ✅ Confirmed (run #38) | CI run #38 still failed; workaround did not resolve the issue |
| Inaccessible CI job logs (API 403) | ✅ Confirmed | Prevents exact failure point determination; all engine evidence unavailable |
| Database service container startup (Ubuntu) | ❓ Unknown | Cannot confirm without accessible logs; services may or may not have started |
| `cargo test` execution with services on ubuntu-latest | ❓ Unknown | Cannot confirm without accessible logs; test binary may or may not have been invoked |
| Genuine three-engine integration evidence | ❌ Not obtained | P2-A remains unaccepted |

## Recommended Corrective Actions (for owner re-authorization)

| Action | Description | Evidence Impact |
|---|---|---|
| **Reassess remediation path** | The GNU target workaround (Option B from original assessment) did not succeed; explore alternative approaches | Requires owner decision on next steps |
| **Document limitations** | Accept 7 PASS + 27 UNVERIFIED = 34; proceed under restrictions | P2-A acceptance deferred; no new evidence gathered |
| **Investigate alternative MSVC fixes** | Explore other ways to resolve `dlltool.exe` issue (e.g., Windows build tools, self-hosted runners) | May enable CI execution if successful |
| **Owner authorization required** | ✅ Yes — before any further CI rerun or workflow modifications |

## Stop Condition

This matrix is complete with the new information from CI run #38. No further agent action is required unless the owner provides direction on the remediation path. Owner approval required for any CI rerun or environment modification.

**P2-A remains unaccepted.** Genuine successful integration evidence does not exist independently for PostgreSQL 16, MySQL 8, or MariaDB 11.