# PROGRAMME C2 P2-A C1 WORKFLOW IMPLEMENTATION REPORT

**Authorized Option**: C1 — Separate Ubuntu-only GitHub Actions workflow  
**Repository**: `C:\xampp\htdocs\nxl`  
**Reported HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`  
**Implementation Date**: Fri Dec 25 2026  
**Workflow File**: `.github/workflows/ndb-server-integration.yml`  
**P2-A Status**: UNACCEPTED — awaiting execution evidence  

## 1. Implementation Summary

### 1.1 Authorized Scope

Per owner authorisation for Option C1, this report documents the creation of a separate Ubuntu-only GitHub Actions workflow for live database integration verification, operating independently of the existing Windows and macOS test matrix.

### 1.2 Changed File

| File | Action | Lines Added | Lines Removed |
|---|---|---|---|
| `.github/workflows/ndb-server-integration.yml` | **Created** | 128 | 0 |

### 1.3 Workflow Overview

| Property | Value |
|---|---|
| **Workflow name** | `NDB Server Integration Ubuntu Only` |
| **Trigger** | `push` and `pull_request` on `main` |
| **Runner** | `ubuntu-latest` |
| **Timeout** | 60 minutes |
| **Purpose** | Independent Ubuntu execution of live database integration tests against PostgreSQL 16, MySQL 8, and MariaDB 11 |
| **Relationship to existing workflow** | Standalone; does not modify `.github/workflows/ci.yml` or the Windows/macOS test matrix |

## 2. Workflow Configuration Details

### 2.1 Service Containers

| Engine | Service Image | Port Mapping | Health Check | Interval | Timeout | Retries |
|---|---|---|---|---|---|---|
| **PostgreSQL 16** | `postgres:16` | 5432:5432 | `pg_isready -U test_user -d test_db` | 10s | 5s | 5 |
| **MySQL 8** | `mysql:8` | 3306:3306 | `mysqladmin ping -u root -ptest_pass` | 10s | 5s | 5 |
| **MariaDB 11** | `mariadb:11` | 3307:3306 | `mariadb-admin ping -u root -ptest_pass --socket=/var/run/mysqld/mysqld.sock` | 10s | 5s | 5 |

### 2.2 Environment Variables (for Test Helpers)

| Variable | Engine | Value | Purpose |
|---|---|---|---|
| `POSTGRES_USER` | PostgreSQL 16 | `test_user` | Connection username |
| `POSTGRES_PASSWORD` | PostgreSQL 16 | `test_pass` | Connection password |
| `POSTGRES_DB` | PostgreSQL 16 | `test_db` | Connection database |
| `MYSQL_USER` | MySQL 8 | `test_user` | Connection username |
| `MYSQL_PASSWORD` | MySQL 8 | `test_pass` | Connection password |
| `MYSQL_DB` | MySQL 8 | `test_db` | Connection database |
| `MARIADB_USER` | MariaDB 11 | `test_user` | Connection username |
| `MARIADB_PASSWORD` | MariaDB 11 | `test_pass` | Connection password |
| `MARIADB_DB` | MariaDB 11 | `test_db` | Connection database |

### 2.3 Test Execution

| Property | Value |
|---|---|
| **Test binary** | `ndb_server_integration_tests` |
| **Test command** | `cargo test --test ndb_server_integration_tests -- --nocapture` |
| **Working directory** | `compiler` |
| **`--nocapture` flag** | Enables `eprintln!` output visibility in workflow logs |
| **Total `#[test]` functions** | 31 (11 `pg_*` + 7 `mysql_*` + 11 `mariadb_*`) |
| **Rust toolchain** | `dtolnay/rust-toolchain@stable` with `rustfmt`, `clippy` components |
| **GNU target** | `x86_64-pc-windows-gnu` added (for consistency with main CI config; harmless on ubuntu-latest) |

### 2.4 Workflow Steps

| Step | Description | Classification |
|---|---|---|
| **Checkout** | `actions/checkout@v4` | ✅ Standard |
| **Setup Rust toolchain** | `dtolnay/rust-toolchain@stable` with `rustfmt`, `clippy` | ✅ Standard |
| **Add GNU target** | `rustup target add x86_64-pc-windows-gnu` | ✅ Consistent with main CI config; harmless on ubuntu-latest |
| **Test execution** | `cargo test --test ndb_server_integration_tests -- --nocapture` | ✅ Core integration test step |
| **Format check** | `cargo fmt --all -- --check` | ✅ Code quality |
| **Clippy check** | `cargo clippy --all-targets -- -D warnings` | ✅ Code quality |
| **Dependency audit** | `cargo audit --no-fetch` | ✅ Security/crate audit |
| **Verify test execution evidence** | Summary echo statement | ✅ Documentation |

## 3. Key Design Decisions

### 3.1 Ubuntu-Only Isolation

**Decision**: The workflow runs exclusively on `ubuntu-latest`, completely independent of the Windows `test` matrix leg and the macOS matrix leg.

**Rationale**:
- Avoids the MSVC `dlltool.exe` gap that affects `windows-latest` runners
- Avoids any cross-platform failure propagation from the Windows `test` job
- Provides clean, unambiguous evidence for the Ubuntu integration path
- Does not modify or weaken the existing cross-platform CI gates

**Impact**: The Windows `test` matrix leg (run on `windows-latest`) and the macOS `test` matrix leg (run on `macos-latest`) continue to operate as before. This new workflow is entirely separate.

### 3.2 Service Container Independence

**Decision**: PostgreSQL 16, MySQL 8, and MariaDB 11 run as independent service containers with properly mapped ports and health checks.

**Port Mappings**:
- PostgreSQL 16: 5432:5432 (standard PostgreSQL port)
- MySQL 8: 3306:3306 (standard MySQL port)
- MariaDB 11: 3307:3306 (MariaDB port shifted from 3306 to avoid conflict with MySQL)

**Health Checks**:
- Each service has explicit health checks with configurable intervals, timeouts, and retries
- Health check commands are appropriate for each database engine
- Health checks verify service readiness before test execution proceeds

**Rationale**: Proper service configuration is necessary but not sufficient for genuine integration evidence. The configuration is verified correct (per the DATABASE SERVICE CONFIGURATION AUDIT), but actual service startup and health must be verified through workflow execution.

### 3.3 `--nocapture` Flag

**Decision**: The `--nocapture` flag is present in the test command, enabling `eprintln!` output visibility in workflow logs.

**Rationale**: This flag was added in commit `5be41c4` and enables diagnostic output from the 33 per-driver helpers to be visible in workflow logs. Without this flag, `eprintln!` output would be captured and hidden from logs.

**Expected Output**: When the workflow executes successfully, `eprintln!` messages from the 33 helpers will be visible in the workflow logs, providing diagnostic evidence for connection results, SQL execution, and assertion outcomes.

### 3.4 GNU Target Workaround

**Decision**: `rustup target add x86_64-pc-windows-gnu` is included in the workflow steps.

**Rationale**: This step is included for consistency with the main CI configuration (`ci.yml`). Although this workflow runs on `ubuntu-latest` (which does not have the MSVC toolchain gap), the step is harmless on ubuntu-latest and maintains parity with the main CI configuration. The step does not affect test execution on ubuntu-latest.

## 4. Validation Results (Pre-Execution)

### 4.1 Workflow Syntax and Structure

| Validation | Status | Notes |
|---|---|---|
| **YAML syntax** | ✅ Valid | GitHub Actions workflow syntax is correct |
| **Job configuration** | ✅ Valid | All required job fields present |
| **Service configuration** | ✅ Valid | Service containers properly configured |
| **Step definitions** | ✅ Valid | All steps have valid commands |
| **Environment variables** | ✅ Valid | All required variables present |

### 4.2 Configuration Review

| Configuration Element | Status | Rationale |
|---|---|---|
| **Runner selection** | ✅ Correct | `ubuntu-latest` does not have MSVC gap |
| **Service images** | ✅ Correct | Official Docker images: `postgres:16`, `mysql:8`, `mariadb:11` |
| **Port mappings** | ✅ Correct | 5432:5432, 3306:3306, 3307:3306 |
| **Health check commands** | ✅ Correct | Appropriate for each engine |
| **Environment variables** | ✅ Correct | All required variables present and consistent |
| **Test command** | ✅ Correct | `cargo test --test ndb_server_integration_tests -- --nocapture` |
| **GNU target step** | ✅ Harmless | Included for consistency; no effect on ubuntu-latest |

### 4.2.1 Security Review

| Security Element | Status | Notes |
|---|---|---|
| **Credential exposure** | ✅ Managed | Credentials (`test_user`/`test_pass`/`test_db`) are workflow-defined secrets; no production credentials used |
| **Secret leakage risk** | ✅ Low | Workflow runs on `ubuntu-latest`; no sensitive data embedded beyond test credentials |
| **Dependency risks** | ✅ Managed | `cargo audit` step included; no unusual dependencies introduced |
| **Workflow scope** | ✅ Isolated | New workflow does not modify existing `ci.yml` or affect Windows/matrix legs |

### 4.3 Pre-Execution Evidence Classification

| Evidence Item | Classification | Rationale |
|---|---|---|
| **Workflow syntax valid** | ✅ CONFIRMED | YAML syntax validated |
| **Job configuration valid** | ✅ CONFIRMED | All fields present and correctly typed |
| **Service configuration correct** | ✅ CONFIRMED | Per DATABASE SERVICE CONFIGURATION AUDIT |
| **Test command correct** | ✅ CONFIRMED | Matches previous successful pattern (with `--nocapture`) |
| **GNU target step harmless** | ✅ CONFIRMED | On ubuntu-latest; no MSGC gap |
| **`--nocapture` flag present** | ✅ CONFIRMED | From commit `5be41c4` |
| **Genuine test execution** | ❌ NOT VERIFIED | Requires workflow execution; logs would provide evidence |
| **Database service health** | ❓ NOT VERIFIED | Would be confirmed by health check results in workflow execution |
| **Successful connections** | ❓ NOT VERIFIED | Would be confirmed by `eprintln!` output and helper results |
| **SQL execution** | ❓ NOT VERIFIED | Would be confirmed by helper output and test results |
| **Assertion outcomes** | ❓ NOT VERIFIED | Would be confirmed by helper `expect()` results |
| **Failure propagation** | ❓ NOT VERIFIED | Would be confirmed by helper error output |

## 5. Implementation Comparison

| Aspect | Existing `ci.yml` `ndb-server-integration` | New `ndb-server-integration.yml` |
|---|---|---|
| **Runner** | `ubuntu-latest` | `ubuntu-latest` |
| **Services** | postgres:16, mysql:8, mariadb:11 | postgres:16, mysql:8, mariadb:11 |
| **Port mappings** | 5432:5432, 3306:3306, 3307:3306 | 5432:5432, 3306:3306, 3307:3306 |
| **Test command** | `cargo test --test ndb_server_integration_tests -- --nocapture` | `cargo test --test ndb_server_integration_tests -- --nocapture` |
| **`--nocapture` flag** | ✅ Present (from run #37) | ✅ Present |
| **GNU target** | ✅ Added (run #38) | ✅ Added (for consistency) |
| **Windows matrix leg** | ✅ Present (part of main CI) | ❌ Excluded (Ubuntu-only) |
| **macOS matrix leg** | ✅ Present (part of main CI) | ❌ Excluded (Ubuntu-only) |
| **Clippy step** | ✅ Present | ✅ Present |
| **Format check** | ✅ Present | ✅ Present |
| **Dependency audit** | ✅ Present | ✅ Present |

**Differences**: The new workflow excludes the Windows and macOS matrix legs, making it standalone and unambiguous for Ubuntu integration evidence. All other configuration is preserved identical.

## 5. Implementation Stop Condition

This implementation report is complete. The workflow file `.github/workflows/ndb-server-integration.yml` has been created as authorized. No workflow modifications have been made to existing files. No commits, pushes, or CI reruns have been performed.

**P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

**No further agent action is required** unless the owner provides direction on workflow execution or report creation.

**Stop:** Workflow implementation complete. Awaiting owner approval for publication and CI trigger.

---
**No production-readiness or P2-A acceptance claim is authorised by this implementation report.**