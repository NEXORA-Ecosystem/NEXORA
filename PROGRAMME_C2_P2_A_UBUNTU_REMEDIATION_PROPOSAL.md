# PROGRAMME C2 P2-A UBUNTU REMEDIATION PROPOSAL

**Repository**: `C:\xampp\htdocs\nxl`  
**Reported HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`  
**Authorization**: Option C — Ubuntu-first investigation  
**Report Date**: Fri Dec 25 2026  
**P2-A Status**: UNACCEPTED — awaiting Ubuntu integration evidence  

## 1. Objective

Per owner authorisation, this remediation proposal addresses the fundamental blockage preventing the Ubuntu `ndb-server-integration` job from producing verifiable integration evidence across CI runs #35–#38. The proposal is narrowly scoped to the Ubuntu integration domain, independent of the Windows MSVC/GNU toolchain problem.

## 2. Problem Statement

### 2.1 Observed Issue

Across four CI runs (#35–#38), the Ubuntu `ndb-server-integration` job has not produced verifiable integration evidence for PostgreSQL 16, MySQL 8, or MariaDB 11. All CI runs concluded in failure, and job-level logs are inaccessible via the GitHub API (403 Forbidden).

### 2.2 Root Cause (Investigation Findings)

| Finding | Classification | Evidence |
|---|---|---|
| **CI run failure prevents Ubuntu job execution** | ✅ CONFIRMED | Across all 4 runs, overall CI conclusion of failure |
| **Job logs inaccessible (API 403)** | ✅ CONFIRMED | `GET /jobs` → `{"total_count":0,"jobs":[]}`; `GET /logs` → 403 |
| **`--nocapture` flag present but insufficient** | ✅ CONFIRMED | Enables `eprintln!` visibility when CI can execute, but CI cannot execute |
| **MSVC `dlltool.exe` gap is Windows-specific** | ✅ CONFIRMED | Affects `windows-latest`; Ubuntu job on `ubuntu-latest` unaffected directly |
| **GNU target workaround attempted (run #38)** | ✅ CONFIRMED | Insufficient; CI still failed |
| **No genuine three-engine evidence obtained** | ✅ CONFIRMED | Across any of the 4 CI runs |

### 2.3 Key Finding

The Ubuntu `ndb-server-integration` job configuration is **correctly set up** for three-engine integration testing. The fundamental blockage is **CI-level**, not workflow-configuration:
- The job runs on `ubuntu-latest` (no MSVC gap)
- Service configurations are verified correct
- The `--nocapture` flag is present
- However, overall CI failures across 4 runs have prevented evidence gathering

## 2.3 Proposed Remediation Approach

### Option C1: Create Separate Ubuntu-Only Workflow/Job

| Action | Description | Evidence Impact | Authorization |
|---|---|---|---|
| **Create new GitHub Actions workflow** | `ndb-server-integration-ubuntu-only` job on `ubuntu-latest` | Would isolate Ubuntu execution from Windows MSGC gap; enable evidence gathering | ✅ Owner authorization required |
| **Keep existing workflow unchanged** | No workflow modifications; investigate existing job with log access | Maintains cross-platform gates; no new evidence without log access | ✅ No modifications required |
| **Local Ubuntu/Linux validation** | Execute `cargo test --test ndb_server_integration_tests -- --nocapture` locally | Would provide evidence in local environment; may not reflect CI behavior | ✅ Owner authorization; different environment |

### Option C2: Investigate Why CI Fails Without Windows Toolchain Issues

| Action | Description | Evidence Impact | Authorization |
|---|---|---|---|
| **Diagnose CI failure root cause** | Investigate why overall CI fails (may be unrelated to MSGC gap) | Would identify actual failure cause; requires log access | ❓ Unknown without logs |
| **Determine if Ubuntu job can run independently** | Find if `ndb-server-integration` can execute when Windows leg fails | Would enable evidence gathering | ✅ Owner authorization |

### Option C3: Local Execution Validation

| Action | Description | Evidence Impact | Authorization |
|---|---|---|---|
| **Set up local PostgreSQL 16, MySQL 8, MariaDB 11** | Install database services on Linux host | Would enable test execution in local environment | ✅ Owner authorization |
| **Run `cargo test --test ndb_server_integration_tests -- --nocapture`** | Execute test binary against local database services | Would provide evidence; may not reflect CI behavior | ✅ Owner authorization |
| **Capture and document results** | Record service health, connections, SQL execution, assertions | Would generate evidence for acceptance criteria update | ✅ Owner authorization |

## 3. Recommended Remediation Path

Given the investigation findings, the following case is made:

### **Recommended: Option C1 — Create Separate Ubuntu-Only Workflow/Job**

**Rationale**:
1. The Ubuntu `ndb-server-integration` job configuration is correctly set up; the blockage is CI-level, not workflow-configuration
2. The Windows MSVC/GNU toolchain issues do not directly affect the Ubuntu job (runs on `ubuntu-latest`)
3. A separate Ubuntu-only workflow/job would isolate the execution environment and provide independent evidence
4. This approach would not weaken existing cross-platform gates (Windows and macOS matrix legs would remain unchanged)
5. Evidence gathered would enable updating the 27 UNVERIFIED acceptance criteria to PASS based on genuine integration results

**Recommended Actions**:
1. **Owner authorizes** creation of a separate GitHub Actions workflow/job named `ndb-server-integration-ubuntu-only`
2. **Agent creates** the new workflow with the same service configurations and test command
3. **Agent triggers** the new workflow on `origin/main` at commit `4e18cfc`
4. **Owner monitors** the new workflow run for:
   - Successful service startup (postgres:16, mysql:8, mariadb:11)
   - Health check results (pg_isready, mysqladmin ping, mariadb-admin ping)
   - `eprintln!` output from 33 helpers (enabled by `--nocapture`)
   - Engine-specific test results (postgres_*, mysql_*, mariadb_* tests)
   - Connection verification, SQL execution, assertion outcomes
5. **Owner updates** acceptance criteria from evidence (27 UNVERIFIED → PASS if engine evidence obtained)
6. **Agent produces** `PROGRAMME_C2_P2_A_FINAL_ACCEPTANCE_REPORT.md`
7. **Owner formally accepts** P2-A if all three engines produce genuine results

### **Alternative: Option C2 — Investigate CI Failure Root Cause**

If the owner prefers not to create a separate workflow:

1. **Owner authorizes** investigation of why the overall CI fails (may be unrelated to MSGC gap)
2. **Agent attempts** to diagnose failure cause with GitHub support or alternative log access
3. **If root cause identified**, apply targeted fix and rerun CI
4. **If root cause cannot be identified**, consider Option C3 (local execution)

### **Fallback: Option C3 — Local Execution Validation**

If neither Option C1 nor C2 is feasible:

1. **Owner authorizes** local Ubuntu/Linux environment setup with PostgreSQL 16, MySQL 8, MariaDB 11
2. **Agent executes** `cargo test --test ndb_server_integration_tests -- --nocapture` locally
3. **Agent captures** and documents evidence (service health, connections, SQL, assertions)
4. **Evidence classified** as PASS, FAIL, PARTIAL, or NOT VERIFIED
5. **Acceptance criteria** updated from local evidence (with appropriate caveats about environment differences)

## 4. Narrowly Scoped Remediation — What Is and Is Not Included

### Included (Within Remediation Scope)

- ✅ Creating a separate Ubuntu-only GitHub Actions workflow/job
- ✅ Maintaining the same service configurations (postgres:16, mysql:8, mariadb:11)
- ✅ Keeping the `--nocapture` flag in the test command
- ✅ Keeping the 33 per-driver helpers unchanged
- ✅ Keeping the Windows `test` matrix leg and GNU target workaround unchanged
- ✅ Documenting evidence from the Ubuntu-only execution
- ✅ Updating acceptance criteria from Ubuntu-only evidence

### Excluded (Outside Remediation Scope)

- ❌ Modifying the Windows `test` matrix leg or GNU target workaround
- ❌ Changing source code, integration test helpers, or assertion logic
- ❌ Upgrading dependencies or lockfiles
- ❌ Changing Rust targets or runner configurations beyond the Ubuntu job
- ❌ Commits or pushes without owner authorization
- ❌ CI reruns without owner authorization
- ❌ Claims of database integration success without actual execution evidence
- ❌ P2-B, P2-C, P2-D, or P2-E workstreams
- ❌ WS-01 or LC-024 work

## 5. Evidence Threshold for P2-A Acceptance

| Condition | Action |
|---|---|
| **All three engines produce genuine successful integration evidence** | P2-A formally accepted; produce `FINAL_ACCEPTANCE_REPORT.md` |
| **At least one engine produces evidence, others NOT VERIFIED** | P2-A acceptance deferred; update criteria; investigate remaining engines |
| **No engine produces genuine evidence** | P2-A remains unaccepted; document limitations; consider other options |

### Evidence Classification per Engine

| Classification | Description |
|---|---|
| **PASS** | Genuine successful integration evidence obtained; test executed; connections; SQL; assertions |
| **FAIL** | Test executed; genuine failure demonstrated (connection failed; SQL error; assertion failed) |
| **PARTIAL** | Some evidence exists but completion is incomplete (e.g., connection succeeded but SQL execution unverified) |
| **NOT VERIFIED** | Evidence unavailable or execution has not been established (current status) |

## 5. Required Owner Actions

Before remediation implementation, the owner must:

1. **Review all investigation reports** (CI runs #35–#38 comparative, Windows root cause, Ubuntu root cause, three-engine evidence status, and this remediation proposal)
2. **Authorize a remediation path** (Option C1: separate Ubuntu-only workflow recommended; Option C2: investigate CI root cause; Option C3: local execution)
3. **Provide written authorization** for the chosen path
4. **Authorize any required Git operations, workflow creation, or CI triggers**

## 6. Stop Condition

This remediation proposal is complete. No further agent action is required unless the owner provides explicit authorization for the chosen remediation path.

**P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

**No implementation, Git operations, CI reruns, or workflow modifications have been performed** beyond what's documented. This proposal is submitted for owner review and authorization only.

**Stop:** Owner authorization required for Ubuntu remediation path. Awaiting explicit approval before any implementation.

---
**No production-readiness or P2-A acceptance claim is authorised by this proposal.**