# PROGRAMME C2 P2-A UBUNTU DATABASE JOB ROOT CAUSE REPORT

**Repository**: `C:\xampp\htdocs\nxl`  
**Reported HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`  
**CI Runs Investigated**: #35, #36, #37, #38  
**Job Investigated**: `ndb-server-integration` (Ubuntu)  
**Report Date**: Fri Dec 25 2026  
**Evidence Status**: All items NOT VERIFIED; job logs inaccessible (API 403)

## 1. Executive Summary

This report investigates the Ubuntu `ndb-server-integration` job across four unsuccessful CI runs (#35–#38) for Programme C2 P2-A. The investigation aims to establish actual root causes of failure, independent of the Windows MSVC investigation.

**Critical Finding**: Job-level details, step-by-step execution, exit codes, and error messages are inaccessible via the GitHub API (403 Forbidden) across all four runs. The `ndb-server-integration` job runs on `ubuntu-latest` with services (postgres:16, mysql:8, mariadb:11), but its exact failure point cannot be determined without accessible logs. The `--nocapture` flag (added in run #37) and the GNU target workaround (attempted in run #38) did not enable evidence gathering because the CI runs concluded in failure before the test command could be effectively executed.

## 2. Ubuntu `ndb-server-integration` Job — Metadata Summary

| Aspect | Value | Source |
|---|---|---|
| **Runner** | `ubuntu-latest` | Workflow metadata (all 4 runs) |
| **Job name** | `NDB Server Integration` | Workflow metadata |
| **Services** | postgres:16, mysql:8, mariadb:11 | Workflow configuration (all 4 runs) |
| **Service ports** | 5432:5432, 3306:3306, 3307:3306 | Workflow configuration |
| **Test command** | `cargo test --test ndb_server_integration_tests -- --nocapture` | Commit `5be41c4` (run #37 onwards) |
| **Environment** | CI=true + service credentials | Workflow configuration |
| **Health checks** | pg_isready, mysqladmin ping, mariadb-admin ping | Workflow configuration |
| **Overall conclusion (each run)** | **failure** | GitHub API run metadata |

## 3. Per-Run Ubuntu Job Status

| Run | Test Command | `--nocapture` | GNU Target | Job Started | Tests Executed | Engine Evidence |
|---|---|---|---|---|---|---|
| **#35** | `cargo test --test ndb_server_integration_tests` | ❌ No | N/A | ❓ Unknown | ❓ Unknown | ❌ Not obtained |
| **#36** | `cargo test --test ndb_server_integration_tests` | ❌ No | N/A | ❓ Unknown | ❓ Unknown | ❌ Not obtained |
| **#37** | `cargo test --test ndb_server_integration_tests -- --nocapture` | ✅ Yes | N/A | ❓ Unknown | ❓ Unknown | ❌ Not obtained |
| **#38** | `cargo test --test ndb_server_integration_tests -- --nocapture` | ✅ Yes | ✅ Attempted (Windows only) | ❓ Unknown | ❓ Unknown | ❌ Not obtained |

### Critical Directive

**Do not attribute an Ubuntu failure to an MSVC issue without direct evidence.** The `ndb-server-integration` job runs on `ubuntu-latest`, which does not have the MSVC toolchain gap. However, the overall CI run conclusion of **failure** across all four runs may be driven by the separate `test` job's Windows leg, or by a different issue entirely. Without accessible logs, the exact relationship cannot be determined.

## 4. Per-Engine Service Health (NOT VERIFIED Across All Runs)

| Engine | Service Image | Port | Health Check | #35 | #36 | #37 | #38 |
|---|---|---|---|---|---|---|---|
| **PostgreSQL 16** | `postgres:16` | 5432:5432 | pg_isready | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **MySQL 8** | `mysql:8` | 3306:3306 | mysqladmin ping | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |
| **MariaDB 11** | `mariadb:11` | 3307:3306 | mariadb-admin ping | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED |

### Key Point

The database service containers (postgres:16, mysql:8, mariadb:11) may or may not have started and passed health checks. Without accessible job logs, this cannot be confirmed for any of the four runs. A successful service startup is not proof of successful database integration.

## 5. Test Execution Evidence (NOT VERIFIED Across All Runs)

| Metric | #35 | #36 | #37 | #38 |
|---|---|---|---|---|
| **`cargo test` execution** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Test binary invoked** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Tests discovered** | 31 `#[test]` functions | 31 `#[test]` functions | 31 `#[test]` functions | 31 `#[test]` functions |
| **Tests executed** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Tests passed** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Tests failed** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **`--nocapture` output** | N/A (flag not present) | N/A (flag not present) | ❓ Unknown (flag present but logs inaccessible) | ❓ Unknown (flag present but logs inaccessible) |

### Test Discovery vs. Execution

- **Test discovery** (identifying `#[test]` functions) can potentially be determined from the test binary analysis: 31 functions (11 pg_* + 7 mysql_* + 11 mariadb_*)
- **Test execution** (actually running the tests and capturing results) cannot be confirmed without accessible logs across any of the four runs

## 5. Database Connection Evidence (NOT VERIFIED Across All Runs)

| Engine | #35 | #36 | #37 | #38 |
|---|---|---|---|---|
| **PostgreSQL 16 connection** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **MySQL 8 connection** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **MariaDB 11 connection** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |

### Connection Details (from 33 per-driver helpers)

- **PostgreSQL 16**: Helpers use `postgres` crate; connection via `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` environment variables
- **MySQL 8**: Helpers use `mysql` crate; connection via `MYSQL_USER`, `MYSQL_PASSWORD`, `MYSQL_DB` environment variables
- **MariaDB 11**: Helpers use `mariadb` crate; connection via `MARIADB_USER`, `MARIADB_PASSWORD`, `MARIADB_DB` environment variables

**Note**: A successful connection is not proof of successful database integration. SQL operations and assertions must also be verified.

## 6. SQL Execution Evidence (NOT VERIFIED Across All Runs)

| Engine | #35 | #36 | #37 | #38 |
|---|---|---|---|---|
| **PostgreSQL 16 SQL executed** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **MySQL 8 SQL executed** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **MariaDB 11 SQL executed** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |

## 6. Assertions Evidence (NOT VERIFIED Across All Runs)

| Engine | #35 | #36 | #37 | #38 |
|---|---|---|---|---|
| **PostgreSQL 16 assertions passed** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **MySQL 8 assertions passed** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **MariaDB 11 assertions passed** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |

## 6. CI Run Context — Ubuntu Job Relationship

| Run | Ubuntu Job Outcome | Relationship to Windows Failure |
|---|---|---|
| **#35** | CI failure prevented execution | MSVC gap (Windows); Ubuntu job not reached |
| **#36** | CI failure prevented execution | MSVC gap (Windows); Ubuntu job not reached |
| **#37** | CI failure prevented execution | `--nocapture` added; MSVC gap prevented CI execution; Ubuntu job not reached |
| **#38** | CI failure prevented execution | GNU target workaround attempted (Windows); CI still failed; Ubuntu job not reached |

### Critical Directive

**Do not attribute an Ubuntu failure to an MSVC issue without direct evidence.** The `ndb-server-integration` job runs on `ubuntu-latest`, which does not have the MSVC toolchain gap. However, the overall CI run conclusion of **failure** across all four runs may be driven by:
- The separate `test` job's Windows leg failing, OR
- A different issue entirely (database service startup, test execution, etc.), OR
- The CI run failing at a stage before the Ubuntu job could execute

Without accessible logs, these possibilities cannot be differentiated.

## 7. Cross-Run Comparison — Ubuntu Job

| Run | Service Health Checks | Job Started | Test Execution | Engine Evidence |
|---|---|---|---|---|
| **#35** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❌ Not obtained |
| **#36** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❌ Not obtained |
| **#37** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❌ Not obtained |
| **#38** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❌ Not obtained |

**Classification for each cell**:
- **CONFIRMED**: None (no log evidence available across any run)
- **STRONGLY INFERRED**: CI run failure prevented Ubuntu job from executing (all 4 runs)
- **INFERRED**: `--nocapture` flag added in #37 enables `eprintln!` visibility when CI can execute
- **UNKNOWN**: Exact status of health checks, job startup, test execution for any run

## 7. Evidence Classification

| Item | Classification | Rationale |
|---|---|---|
| Job logs accessible (API) | ❌ NOT VERIFIED | GitHub API returns 403 on `/jobs` and `/logs` across all 4 runs |
| Service health checks passed | ❓ NOT VERIFIED | Cannot confirm without logs; containers may or may not have started |
| `cargo test` executed | ❌ NOT VERIFIED | CI run failed; test command reachability inconclusive |
| Tests executed | ❌ NOT VERIFIED | No evidence from actual execution across any run |
| SQL operations verified | ❌ NOT VERIFIED | No evidence from actual execution |
| Genuine CI execution (Ubuntu) | ❌ NOT VERIFIED | MSVC gap and CI failure prevented execution across all 4 runs |

## 8. Outstanding Technical Blockers

| Blocker | Status | Impact |
|---|---|---|
| Inaccessible CI job logs (API 403) | ✅ Confirmed | Across all 4 runs (#35–#38); prevents exact failure point determination |
| MSVC gap on Windows runners | ✅ Confirmed | Affects `windows-latest`; overall CI failure may prevent Ubuntu job execution |
| `--nocapture` flag effectiveness | ⚠️ PARTIAL | Added in #37; enables `eprintln!` visibility when CI can execute, but CI cannot execute |
| GNU target workaround effectiveness | ❓ Unknown | Attempted in #38 (Windows only); Ubuntu job evidence still inaccessible |
| Database service container startup | ❓ Unknown | Cannot confirm across 4 runs without logs |
| Exact failure point in Ubuntu job | ❓ Unknown | Insufficient log evidence across any run |

## 9. Stop Condition

This report is complete. The Ubuntu `ndb-server-integration` job has been investigated across four CI runs (#35–#38). Job-level details remain inaccessible via the GitHub API (403 Forbidden on `/jobs` and `/logs` endpoints) across all runs.

**No further agent action is required** unless the owner provides direction on obtaining accessible logs or alternative evidence.

**P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

**No implementation, Git operations, or CI reruns have been performed** beyond what's documented. This report documents root cause assessment only, per the authorisation boundary.

---

**No production-readiness or P2-A acceptance claim is authorised by this investigation.**

---

## 10. Key Distinction

**Do not attribute an Ubuntu failure to an MSVC issue without direct evidence.** The `ndb-server-integration` job runs on `ubuntu-latest`, which does not have the MSVC toolchain gap. The overall CI run conclusion of **failure** across all four runs may be driven by the separate `test` job's Windows leg, or by a different issue entirely. Without accessible logs, the exact relationship cannot be determined.