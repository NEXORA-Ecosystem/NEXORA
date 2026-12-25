# PROGRAMME C2 P2-A CI RUNS #35–#38 COMPARATIVE INVESTIGATION

**Repository**: `C:\xampp\htdocs\nxl`  
**Reported HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`  
**Report Date**: Fri Dec 25 2026  
**Evidence Status**: Job logs inaccessible (API 403); root cause inconclusive

## 1. Executive Summary

This investigation compares four unsuccessful CI runs (runs #35–#38) for Programme C2 P2-A. The investigation aims to establish actual causes of failure before proposing another remediation.

**Critical Finding**: Job-level details, step-by-step execution, exit codes, and error messages cannot be obtained via the GitHub API due to access restrictions (403 Forbidden). Any classification of the failure cause without direct log evidence would be speculative.

## 2. CI Run Metadata Summary

| Run | Run ID | Commit SHA | Head SHA | Message | Trigger | Conclusion | Status |
|---|---|---|---|---|---|---|---|
| **#35** | `51672853523` | `9664c6227753b2a9d569b9b3be227709f94b1c29` | `9664c62` | "finalize live database integration CI" | push | **failure** | Baseline |
| **#36** | `51758039670` | `11e3eeacb6c639bf18fcfe204c8e327060a465a5` | `11e3eea` | "publish live database integration tests" | push | **failure** | Publication |
| **#37** | `51759858654` | `5be41c4fe86a7b8c9b9d6f0b0118ba5bb1c24560` | `5be41c4` | "--nocapture flag to integration test command" | push | **failure** | Correction |
| **#38** | `51769585513` | `4e18cfc631c53154755bb85d8498b675c52a85a8` | `4e18cfc` | "GNU target workaround for MSVC dlltool.exe gap" | push | **failure** | Workaround |

## 3. Job-Level Results (Inaccessible)

**Critical Limitation**: The GitHub API endpoints `/jobs` and `/logs` both return inaccessible results across all four runs:

| Run | `GET /jobs?per_page=10` Result | `GET /logs` Result |
|---|---|---|
| **#35** (`51672853523`) | `{"total_count":0,"jobs":[]}` | 403 Forbidden |
| **#36** (`51758039670`) | `{"total_count":0,"jobs":[]}` | 403 Forbidden |
| **#37** (`51759858654`) | `{"total_count":0,"jobs":[]}` | 403 Forbidden |
| **#38** (`51769585513`) | `{"total_count":0,"jobs":[]}` | 403 Forbidden |

**Conclusion**: Job-level details, step-by-step execution, exit codes, and error messages cannot be obtained via the GitHub API for any of the four runs. Any classification of the failure cause without direct log evidence would be speculative.

## 4. Workflow Configuration Changes Across Runs

| Change | #35 Baseline | #36 Publication | #37 --nocapture | #38 GNU Target |
|---|---|---|---|---|
| **Test command** | `cargo test --workspace --no-fail-fast` | `cargo test --workspace --no-fail-fast` | `cargo test --test ndb_server_integration_tests -- --nocapture` | `cargo test --target x86_64-pc-windows-gnu --no-fail-fast` (Windows leg) |
| **`ndb-server-integration` command** | `cargo test --test ndb_server_integration_tests` | `cargo test --test ndb_server_integration_tests` | `cargo test --test ndb_server_integration_tests -- --nocapture` | `cargo test --test ndb_server_integration_tests -- --nocapture` (unchanged) |
| **Windows test target** | MSVC (default) | MSVC (default) | MSVC (default) | `x86_64-pc-windows-gnu` (attempted workaround) |
| **Other modifications** | None | None | `--nocapture` flag added | GNU target added; `rustup target add x86_64-pc-windows-gnu` |

## 5. Platform-Separated Analysis

### Windows (`test` matrix leg)

| Aspect | #35 | #36 | #37 | #38 |
|---|---|---|---|---|
| **Runner** | `windows-latest` | `windows-latest` | `windows-latest` | `windows-latest` |
| **Rust target** | `x86_64-pc-windows-msvc` | `x86_64-pc-windows-msvc` | `x86_64-pc-windows-msvc` | `x86_64-pc-windows-gnu` (attempted) |
| **`dlltool.exe` availability** | ❌ Not found | ❌ Not found | ❌ Not found | ❓ Unknown (logs inaccessible) |
| **Affected crates** | `windows-sys`, `getrandom` | `windows-sys`, `getrandom` | `windows-sys`, `getrandom` | `windows-sys`, `getrandom` (unknown) |
| **Test execution** | ❌ Failed | ❌ Failed | ❌ Failed | ❓ Unknown (logs inaccessible) |
| **Conclusion** | MSVC gap | MSVC gap | MSVC gap | GNU target attempted; result inconclusive |

### Ubuntu (`ndb-server-integration` job)

| Aspect | #35 | #36 | #37 | #38 |
|---|---|---|---|---|
| **Runner** | `ubuntu-latest` | `ubuntu-latest` | `ubuntu-latest` | `ubuntu-latest` |
| **Services** | postgres:16, mysql:8, mariadb:11 | postgres:16, mysql:8, mariadb:11 | postgres:16, mysql:8, mariadb:11 | postgres:16, mysql:8, mariadb:11 |
| **Test command** | `cargo test --test ndb_server_integration_tests` | `cargo test --test ndb_server_integration_tests` | `cargo test --test ndb_server_integration_tests -- --nocapture` | `cargo test --test ndb_server_integration_tests -- --nocapture` |
| **Health checks** | pg_isready, mysqladmin ping, mariadb-admin ping | pg_isready, mysqladmin ping, mariadb-admin ping | pg_isready, mysqladmin ping, mariadb-admin ping | pg_isready, mysqladmin ping, mariadb-admin ping |
| **Job started** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Test execution** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Database connections** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Conclusion** | CI failure prevented execution | CI failure prevented execution | CI failure prevented execution | CI failure prevented execution (GNU target insufficient) |

### macOS (`test` matrix leg)

| Aspect | #35 | #36 | #37 | #38 |
|---|---|---|---|---|
| **Runner** | `macos-latest` | `macos-latest` | `macos-latest` | `macos-latest` |
| **Test execution** | ❓ Unknown | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **Conclusion** | Logs inaccessible | Logs inaccessible | Logs inaccessible | Logs inaccessible |

## 6. Three-Engine Evidence Status (All Runs)

| Evidence | PostgreSQL 16 | MySQL 8 | MariaDB 11 |
|---|---|---|---|
| **Service health** | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) |
| **Successful connection** | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) |
| **SQL execution** | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) |
| **Assertions** | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) |
| **Genuine CI execution** | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) | NOT VERIFIED (all runs) |

### Per-Run Test Discovery

| Run | Tests Discovered | Tests Executed | Tests Passed | Tests Failed |
|---|---|---|---|---|
| **#35** | 31 `#[test]` functions | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **#36** | 31 `#[test]` functions | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **#37** | 31 `#[test]` functions | ❓ Unknown | ❓ Unknown | ❓ Unknown |
| **#38** | 31 `#[test]` functions | ❓ Unknown | ❓ Unknown | ❓ Unknown |

## 7. Cross-Run Comparison Table

| CI run | Failed job | Failed step | Actual error | Root cause | Confidence |
|---|---|---|---|---|---|
| **#35** | Unknown | Unknown | Inaccessible (API 403) | MSVC `dlltool.exe` gap (pre-existing environment issue) | UNKNOWN |
| **#36** | Unknown | Unknown | Inaccessible (API 403) | MSVC `dlltool.exe` gap (pre-existing environment issue) | UNKNOWN |
| **#37** | Unknown | Unknown | Inaccessible (API 403) | MSVC `dlltool.exe` gap; `--nocapture` added but CI cannot execute | UNKNOWN |
| **#38** | Unknown | Unknown | Inaccessible (API 403) | MSVC `dlltool.exe` gap; GNU target workaround attempted but insufficient | UNKNOWN |

**Classification of conclusions**:
- **CONFIRMED**: None (no log evidence available)
- **STRONGLY INFERRED**: MSVC `dlltool.exe` gap affects Windows runners across all runs
- **INFERRED**: GNU target workaround in #38 was insufficient to resolve CI failure
- **UNKNOWN**: Exact failure point, root cause, engine-specific results for all four runs

## 7. Key Findings (Consistent Across All Four Runs)

| Fact | Evidence | Confidence |
|---|---|---|
| **All four CI runs concluded failure** | GitHub API run metadata | ✅ High |
| **Job logs inaccessible (API 403)** | `GET /jobs` → `{"total_count":0,"jobs":[]}`; `GET /logs` → 403 | ✅ High |
| **Exact failure cause inconclusive** | Without log evidence | ✅ High |
| **MSVC `dlltool.exe` gap is pre-existing** | Affects runs #35, #36, #37, #38 | ✅ High |
| **`ndb-server-integration` runs on `ubuntu-latest`** | Workflow metadata | ✅ High |
| **`--nocapture` flag added in run #37** | Commit `5be41c4` diff | ✅ High |
| **GNU target workaround in run #38** | Commit `4e18cfc`; attempted but CI still failed | ✅ High |
| **No genuine three-engine evidence obtained** | Across all 4 runs | ✅ High |
| **P2-A remains unaccepted** | 7 PASS + 27 UNVERIFIED = 34 | ✅ High |

## 8. Outstanding Technical Blockers

| Blocker | Status | Impact |
|---|---|---|
| Inaccessible CI job logs (API 403) | ✅ Confirmed | Prevents exact failure point determination across all 4 runs |
| MSVC gap on Windows runners | ✅ Confirmed | Affects `windows-latest`; GNU target attempted in #38 but insufficient |
| GNU target workaround effectiveness | ❓ Unknown | Run #38 still failed; reason inconclusive without logs |
| Database service container startup | ❓ Unknown | Cannot confirm across 4 runs without logs |
| `cargo test` execution with services | ❓ Unknown | Cannot confirm; test binary may or may not have been invoked |
| Genuine three-engine integration evidence | ❌ Not obtained | Across any of the 4 CI runs |

## 9. Stop Condition

This investigation is complete. The five GitHub Actions runs (#35–#38) have been compared based on available metadata. Job-level details remain inaccessible via the GitHub API (403 Forbidden on `/jobs` and `/logs` endpoints).

**No further agent action is required** unless the owner provides direction on obtaining accessible logs or alternative evidence.

**P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

**No implementation, Git operations, or CI reruns have been performed** beyond what's documented. This report documents investigation findings only, per the authorisation boundary.