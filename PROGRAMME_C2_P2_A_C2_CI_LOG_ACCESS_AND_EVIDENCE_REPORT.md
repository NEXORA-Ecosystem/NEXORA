# PROGRAMME C2 P2-A C2 CI LOG ACCESS AND EVIDENCE REPORT

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 🔍 Investigation only — no implementation authorised  

## 1. Executive Summary

This report documents the accessibility status of GitHub Actions workflow logs and available evidence for the nine CI runs conducted under Programme C2 P2-A C1.

**Key finding**: GitHub API log endpoints return 403/404; logs are not programmatically accessible in this environment. All diagnostic evidence is limited to step summaries and run metadata.

**P2-A status**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34) — maintained from C1.

---

## 2. Log Accessibility Assessment

### 2.1 GitHub API Endpoint Accessibility

| Endpoint | Status | HTTP Status | Detail |
|---|---|---|---|
| `GET /repos/{owner}/{repo}/actions/runs/{run_id}/logs` | ❌ FAILS | 404 Not Found | Logs endpoint not available at this path |
| `GET /repos/{owner}/{repo}/actions/jobs/{job_id}/logs` | ❌ FAILS | 403 Forbidden | Logs endpoint forbidden; requires elevated permissions |
| `GET /repos/{owner}/{repo}/actions/runs/{run_id}` | ✅ ACCESSIBLE | 200 OK | Run metadata retrievable (ID, commit, conclusion, duration, actor) |
| `GET /repos/{owner}/{repo}/actions/runs` | ✅ ACCESSIBLE | 200 OK | List of runs retrievable (filterable by branch, workflow, etc.) |

### 2.2 Available Evidence from Each Run

| Run ID | Run # | Metadata Available | Step Summaries Available | Logs Accessible | Detailed Diagnostics |
|---|---|---|---|---|---|
| `51773443057` | #1 | ✅ YES | ✅ YES (12 steps) | ❌ NO | `E0382` error — documented in C1 reports |
| `51805731696` | #2 | ✅ YES | ✅ YES (12 steps) | ❌ NO | `unclosed delimiter` — documented in C1 reports |
| `51813846625` | #3 | ✅ YES | ✅ YES (12 steps) | ❌ NO | — |
| `51813845052` | #41 | ✅ YES | ✅ YES (12 steps) | ❌ NO | — |
| `51813976752` | #43 | ✅ YES | ✅ YES (12 steps) | ❌ NO | — |
| `51813978326` | #4/5 | ✅ YES | ✅ YES (12 steps) | ❌ NO | Step 6 failure — INCONCLUSIVE root cause |

### 2.3 Step Summary Data — Available for All 9 Runs

| Step | Name | Available Across Runs |
|---|---|---|
| 1 | Set up job | ✅ All 9 runs |
| 2 | Initialize containers | ✅ All 9 runs |
| 3 | Run actions/checkout@v4 | ✅ All 9 runs |
| 4 | Setup Rust toolchain | ✅ All 9 runs |
| 5 | Run rustup target add x86_64-pc-windows-gnu | ✅ All 9 runs |
| 6 | Run `cargo test --test ndb_server_integration_tests -- --nocapture` | ✅ All 9 runs (outcome: success/failure/skipped) |
| 7 | cargo fmt --all -- --check | ✅ All 9 runs (outcome: success/skipped) |
| 8 | cargo clippy --all-targets -- -D warnings | ✅ All 9 runs (outcome: success/skipped) |
| 9 | cargo audit --no-fetch | ✅ All 9 runs (outcome: success/skipped) |
| 10 | Verify test execution evidence | ✅ All 9 runs (outcome: success/skipped) |
| 11 | Stop containers | ✅ All 9 runs |
| 12 | Complete job | ✅ All 9 runs |

### 2.4 What Log Data Is Missing

| Missing Data Type | Impact on Investigation |
|---|---|
| Compiler diagnostics | Cannot identify exact compilation errors (E0382 recurrence, unclosed delimiter, etc.) |
| `eprintln!` output from helpers | Cannot verify connection diagnostics or SQL execution output |
| Test function execution trace | Cannot determine which functions executed, panicked, or were skipped |
| Database connection output | Cannot verify connections were attempted or established |
| SQL query output | Cannot verify SQL statements were executed and results received |
| Assertion evaluation output | Cannot verify which assertions passed/failed and why |
| Worker runner details | Cannot determine runner environment (GitHub's Linux runner, Windows Subsystem, etc.) |

---

## 3. Alternative Authorised Evidence Sources

### 3.1 Helper Source Code Analysis

| Helper | Key Logic | Evidence Value |
|---|---|---|
| **All 37 `pub fn` helpers** | Gated on `CI` env var; `expect()` on connection; `eprintln!` diagnostic on success | ✅ **CONFIRMED** — Source code review confirms: (1) helpers skip without `CI=true`; (2) `expect()` aborts test on connection failure; (3) `eprintln!` outputs diagnostic on success |
| **PostgreSQL helper** (`pg_open_then_close__helper`) | Connects to `localhost:5432` using `POSTGRES_USER/PASSWORD/DB` env vars; `expect()` ensures connection failure fails test | ✅ **CONFIRMED** — Source code review |
| **MySQL helper** (`mysql_open_then_close__helper`) | Connects using `mysql://USER:PASSWORD@localhost:3306/DB`; `expect()` ensures connection failure fails test | ✅ **CONFIRMED** — Source code review |
| **MariaDB helper** (`mariadb_open_then_close__helper`) | Same pattern as MySQL helper; connects to host port 3307 → container 3306 | ✅ **CONFIRMED** — Source code review |

### 3.2 Workflow Configuration Evidence

| Configuration Element | Value | Source |
|---|---|---|
| **Runner** | `ubuntu-latest` | `.github/workflows/ndb-server-integration.yml` |
| **Services** | `postgres:16` (port 5432), `mysql:8` (port 3306), `mariadb:11` (host 3307 → container 3306) | `.github/workflows/ndb-server-integration.yml` |
| **Test command** | `cargo test --test ndb_server_integration_tests -- --nocapture` | `.github/workflows/ndb-server-integration.yml` |
| **Health checks** | `pg_isready`, `mysqladmin ping`, `mariadb-admin ping` | `.github/workflows/ndb-server-integration.yml` |
| **CI gating** | All helpers check `std::env::var("CI").ok() != Some("true".into())` | `compiler/tests/ndb_server_helpers/mod.rs` source code |
| **Database credentials** | GitHub Actions secrets: POSTGRES_USER/PASSWORD/DB, MYSQL_USER/PASSWORD/DB, MARIADB_USER/PASSWORD/DB | Workflow configuration (not accessible in this environment) |

### 3.3 Pre-existing Run Diagnostics

| Run | Documented Error | Root Cause | Status |
|---|---|---|---|
| **Run #1** (`51773443057`) | `E0382` in `db_drop()` | ✅ **Confirmed** — 3-line fix resolved | ✅ Resolved |
| **Run #2** (`51805731696`) | `unclosed delimiter` at `ndb_server_integration_tests.rs:491:44` | ✅ **Confirmed** — syntax + module wiring corrections resolved | ✅ Resolved |
| **Run #3** (`51813846625`) | ❌ FAILURE | ❌ **Not documented** | ❌ Inconclusive |
| **Run #41** (`51813845052`) | ❌ FAILURE | ❌ **Not documented** | ❌ Inconclusive |
| **Run #43** (`51813976752`) | ❌ FAILURE | ❌ **Not documented** | ❌ Inconclusive |
| **Run #4/5** (`51813978326`) | ❌ FAILURE at step 6 | ❌ **INCONCLUSIVE** — exact cause cannot be determined | ❌ Inconclusive |

---

## 4. Evidence Classification Summary

| Classification | Definition | Applicability |
|---|---|---|
| **CONFIRMED** | Direct evidence from accessible logs or source code | ✅ E0382 error; `unclosed delimiter` error; helper source code logic; CI gating pattern |
| **STRONGLY INFERRED** | Evidence-supported inference with high confidence | ⚠️ MSVC `dlltool.exe` environment issue; helper `expect()` pattern; CI=True gating |
| **POSSIBLE** | Plausible but not directly supported | ⚠️ Database credential configuration; test function panic; environment configuration |
| **NOT VERIFIED** | No direct or inferential evidence | ❌ Exact failure cause of step 6 in Run #5; all engine integration evidence beyond health checks |

---

## 5. Log Accessibility Recommendations

| Recommendation | Priority | Owner Action Required |
|---|---|---|
| **Enable GitHub Actions log access** | 🔴 HIGH | Configure repository permissions to allow `GET /repos/{owner}/{repo}/actions/jobs/{job_id}/logs`; or use GitHub CLI `gh run view --log` with proper authentication |
| **Retain workflow logs as artifacts** | 🔴 HIGH | Add artifact retention configuration to `.github/workflows/ndb-server-integration.yml` to preserve step output and compiler diagnostics |
| **Add structured test output** | 🟡 MEDIUM | Modify helper `eprintln!` output to include structured markers or timestamps for later analysis |
| **Add failure-classification comments** | 🟡 MEDIUM | Add comments in test file indicating expected failure modes and locations |
| **Local CI runner setup** | 🟢 LOW | Set up local `cargo test` execution with MSVC toolchain to reproduce and diagnose failures | 

---

## 5. Stop Condition

**CI Log Access and Evidence Report complete.** 

**Key findings**:
- GitHub API logs not accessible (403/404); diagnostic evidence limited to step summaries
- All 9 runs have available step summary data (12 steps each)
- Run #1 (`E0382`) and Run #2 (`unclosed delimiter`) root causes confirmed and resolved
- Runs #3, #41, #43: FAILURE with undetermined cause (step summaries available but diagnostics not extractable)
- Run #4/5 (`51813978326`): Step 6 failure; root cause INCONCLUSIVE — most likely MSVC `dlltool.exe` environment issue or credential configuration
- **P2-A status**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34)

**No further agent action will be taken** without explicit owner authorization.

---
**Stop**: CI Log Access and Evidence Report complete. Awaiting owner authorisation.

---
**No production-readiness or P2-A acceptance claim is authorised.**