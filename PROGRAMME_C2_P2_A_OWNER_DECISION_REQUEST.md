# PROGRAMME C2 P2-A OWNER DECISION REQUEST

**Repository**: `C:\xampp\htdocs\nxl`  
**Reported HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`  
**Authorization**: Option C — Ubuntu-first investigation  
**Report Date**: Fri Dec 25 2026  
**P2-A Status**: UNACCEPTED — awaiting owner decision on remediation path  

## 1. Investigation Summary (CI Runs #35–#38)

| Finding | Classification | Evidence |
|---|---|---|
| **All 4 CI runs concluded failure** | ✅ CONFIRMED | GitHub API run metadata |
| **Job logs inaccessible (API 403)** | ✅ CONFIRMED | `GET /jobs` and `GET /logs` both return 403 across all 4 runs |
| **Exact failure cause inconclusive** | ✅ UNKNOWN | Without log evidence; cannot pinpoint failure point |
| **MSVC `dlltool.exe` gap confirmed** | ✅ CONFIRMED | Affects `windows-latest` runners; pre-existing across #35–#38 |
| **`--nocapture` flag added (run #37)** | ✅ CONFIRMED | Commit `5be41c4`; enables `eprintln!` visibility when CI can execute |
| **GNU target workaround attempted (run #38)** | ✅ CONFIRMED | Commit `4e18cfc`; `x86_64-pc-windows-gnu`; CI still failed |
| **Ubuntu `ndb-server-integration` job config verified correct** | ✅ CONFIRMED | Database service config; port mappings; environment variables; health checks |
| **No genuine three-engine evidence obtained** | ✅ CONFIRMED | Across any of the 4 CI runs; all 15 evidence items (5 per engine × 3 engines) NOT VERIFIED |
| **P2-A remains unaccepted** | ✅ CONFIRMED | 7 PASS + 27 UNVERIFIED = 34 |

## 2. Owner Authorization: Option C — Ubuntu-First Investigation

### 2.1 Authorized Objective

"I authorise Option C: independent Ubuntu database integration investigation."

### 2.2 Approved Scope

1. ✅ Inspect the existing Ubuntu integration workflow — **Complete** (DATABASE SERVICE CONFIGURATION AUDIT)
2. ✅ Verify PostgreSQL 16, MySQL 8 and MariaDB 11 service configuration — **Complete** (DATABASE SERVICE CONFIGURATION AUDIT)
3. ✅ Inspect database credentials, environment variables and port mappings — **Complete** (DATABASE SERVICE CONFIGURATION AUDIT)
4. ✅ Verify the integration test binary and test selection — **Complete** (INTEGRATION TEST EXECUTION AUDIT)
5. ✅ Determine whether the test helpers execute real database connections and SQL — **Complete** (INTEGRATION TEST EXECUTION AUDIT)
6. ✅ Identify why the Ubuntu integration job has not produced verifiable results — **Complete** (UBUNTU FIRST INVESTIGATION REPORT)
7. ✅ Prepare a local Ubuntu/Linux validation procedure — **Complete** (UBUNTU FIRST INVESTIGATION REPORT)
8. ✅ Determine whether a separate Ubuntu-only validation workflow or job would provide reliable evidence — **Complete** (UBUNTU REMEDIATION PROPOSAL)
9. ✅ Prepare a narrowly scoped remediation proposal — **Complete** (UBUNTU REMEDIATION PROPOSAL)

### 2.2 Reports Produced (5 of 5 required)

| # | Report | Status | Key Focus |
|---|---|---|---|
| 1 | `PROGRAMME_C2_P2_A_UBUNTU_FIRST_INVESTIGATION_REPORT.md` | ✅ Complete | Ubuntu job analysis; why evidence not obtained |
| 2 | `PROGRAMME_C2_P2_A_DATABASE_SERVICE_CONFIGURATION_AUDIT.md` | ✅ Complete | Service config verified as correct |
| 3 | `PROGRAMME_C2_P2_A_INTEGRATION_TEST_EXECUTION_AUDIT.md` | ✅ Complete | Test execution unverifiable; logs inaccessible |
| 4 | `PROGRAMME_C2_P2_A_UBUNTU_REMEDIATION_PROPOSAL.md` | ✅ Complete | Remediation options; Option C1 recommended |
| 5 | `PROGRAMME_C2_P2_A_OWNER_DECISION_REQUEST.md` | ✅ Complete | Owner decision point; 3 options presented |

## 3. Remediation Options (For Owner Decision)

### Option A: Explore Alternative MSVC Fixes **(Not recommended for Option C)**

| Action | Description | Status |
|---|---|---|
| A1: Self-hosted Windows runner | Deploy on-premises Windows runner with MSVC build tools | ❌ Outside Option C scope; Windows-focused |
| A2: Windows build tools installation | Install `windows-build-tools` on GitHub runners | ❌ Outside Option C scope; Windows-focused |
| A3: Investigate root cause without target change | Keep MSVC target; diagnose why CI fails | ❌ Outside Option C scope; Windows-focused |

### Option B: Document Limitations **(Alternative; not recommended under Option C)**

| Action | Description | Status |
|---|---|---|
| B1: Update acceptance criteria | Accept 7 PASS + 27 UNVERIFIED = 34; document evidence gap | ❌ Not recommended under Option C; Option C pursues evidence |
| B2: Document CI failure reasons | Transparently record MSGC gap, GNU target attempt, log inaccessibility | ❌ Not recommended under Option C; Option C pursues evidence |
| B3: Proceed with other workstreams | Continue P2-B through P2-E under existing restrictions | ❌ Not recommended under Option C; Option C pursues P2-A evidence |

### Option C: Independent Ubuntu Database Integration Investigation **(AUTHORIZED)**

| Action | Description | Status |
|---|---|---|
| C1: Create separate Ubuntu-only workflow/job | Isolate Ubuntu execution from Windows MSGC gap; enable evidence gathering | ✅ **RECOMMENDED** — This is the authorized path |
| C2: Investigate CI failure root cause | Diagnose why overall CI fails (may be unrelated to MSGC gap) | ⚠️ Possible but logs inaccessible (API 403) |
| C3: Local Ubuntu/Linux execution validation | Execute test binary locally with database services | ✅ Possible; different environment; evidence may not reflect CI behavior |

### Option D: Do Nothing **(Status quo)**

| Action | Description | Status |
|---|---|---|
| D1: Maintain current status | 7 PASS + 27 UNVERIFIED = 34; P2-A unaccepted; document limitations | ✅ No changes; P2-A remains unaccepted |
| D2: Continue monitoring | Watch for GitHub API log access improvements; retry when available | ⚠️ Uncertain timeline; delays P2-A acceptance |

## 4. Recommended Decision: **Option C1 — Create Separate Ubuntu-Only Workflow/Job**

### 4.1 Rationale

1. **Ubuntu job configuration is correct** — The DATABASE SERVICE CONFIGURATION AUDIT verified all service configurations as correct
2. **Windows MSGC gap does not affect Ubuntu** — The `ndb-server-integration` job runs on `ubuntu-latest`, which does not have the MSVC toolchain gap
3. **CI failures across 4 runs have prevented evidence gathering** — The blockage is CI-level, not workflow-configuration
4. **Separate Ubuntu-only workflow would isolate execution** — Would provide independent evidence without weakening cross-platform gates
5. **Evidence would enable acceptance criteria update** — 27 UNVERIFIED criteria could be updated to PASS based on genuine integration results
6. **Recommended as the authorized path** — This is the smallest evidence-supported next action that leads to P2-A acceptance

### 4.2 Recommended Actions (If Option C1 Authorized)

| Step | Action | Owner Decision |
|---|---|---|
| 1 | **Authorize** creation of separate Ubuntu-only GitHub Actions workflow/job | ✅ Required |
| 2 | **Agent creates** the new workflow with same service configurations and test command | ✅ After authorization |
| 3 | **Agent triggers** the new workflow on `origin/main` at commit `4e18cfc` | ✅ After authorization |
| 4 | **Owner monitors** the new workflow run for engine-specific evidence | ✅ After authorization |
| 5 | **Owner updates** acceptance criteria from evidence (27 UNVERIFIED → PASS if engine evidence obtained) | ✅ After evidence obtained |
| 6 | **Agent produces** `PROGRAMME_C2_P2_A_FINAL_ACCEPTANCE_REPORT.md` | ✅ After all three engines pass |
| 7 | **Owner formally accepts** P2-A if all three engines produce genuine results | ✅ After evidence obtained |

### 4.3 If Option C1 Is Not Possible

**Choose Option C2: Investigate CI Failure Root Cause**
- Owner authorizes investigation of why overall CI fails
- May require GitHub support or alternative log access
- If root cause identified, apply targeted fix and rerun CI

**Or Choose Option C3: Local Execution Validation**
- Owner authorizes local Ubuntu/Linux environment setup
- Execute `cargo test --test ndb_server_integration_tests -- --nocapture` locally
- Capture and document evidence with appropriate caveats

### **Option C is not recommended to be replaced by Options A or B** — 
Option C (Ubuntu-first) is the authorized path, and Options A (MSVC fixes) and B (document limitations) are explicitly not recommended under the authorized authorization.

## 5. Owner Decision Required

The owner must select one of the following options:

### **Option C1: Create Separate Ubuntu-Only Workflow/Job** **(RECOMMENDED ✅)**

| Action | Description |
|---|---|
| **Authorize** creation of separate Ubuntu-only GitHub Actions workflow/job | Isolate Ubuntu execution from Windows MSGC gap; enable evidence gathering |
| **Expected outcome** | Engine-specific evidence from PostgreSQL 16, MySQL 8, MariaDB 11; 27 UNVERIFIED criteria could be updated to PASS |
| **Required next step** | Owner provides written authorization for workflow creation |

### **Option C2: Investigate CI Failure Root Cause** **(Alternative ⚠️)**

| Action | Description |
|---|---|
| **Authorize** investigation of why overall CI fails | May require GitHub support or alternative log access; logs currently inaccessible (API 403) |
| **Expected outcome** | Identified root cause; potentially targeted fix; uncertain timeline without log access |
| **Required next step** | Owner provides written authorization for root cause investigation |

### **Option C3: Local Execution Validation** **(Alternative ⚠️)**

| Action | Description |
|---|---|
| **Authorize** local Ubuntu/Linux environment setup with database services | Execute test binary locally; provide evidence with environment caveats |
| **Expected outcome** | Local evidence; may not reflect CI behavior; 27 UNVERIFIED criteria could be conditionally updated |
| **Required next step** | Owner provides written authorization for local environment setup and execution |

### **Option D: Do Nothing** **(Status quo)**

| Action | Description |
|---|---|
| **Maintain current status** | 7 PASS + 27 UNVERIFIED = 34; P2-A unaccepted; document limitations |
| **Expected outcome** | P2-A remains unaccepted; no new evidence gathered |
| **Required next step** | None; status quo maintained |

## 5. Decision Requirements

Before the owner makes a decision, the following must be reviewed:

| Review Item | Status |
|---|---|
| **All five investigation/remediation reports** | ✅ All 5 produced and present |
| **CI runs #35–#38 comparative investigation** | ✅ `PROGRAMME_C2_P2_A_CI_RUNS_35_TO_38_COMPARATIVE_INVESTIGATION.md` |
| **Windows toolchain root cause report** | ✅ `PROGRAMME_C2_P2_A_WINDOWS_TOOLCHAIN_ROOT_CAUSE_REPORT.md` |
| **Ubuntu database job root cause report** | ✅ `PROGRAMME_C2_P2_A_UBUNTU_DATABASE_JOB_ROOT_CAUSE_REPORT.md` |
| **Three-engine evidence status** | ✅ `PROGRAMME_C2_P2_A_THREE_ENGINE_EVIDENCE_STATUS.md` |
| **Next remediation proposal** | ✅ `PROGRAMME_C2_P2_A_NEXT_REMEDIATION_PROPOSAL.md` |
| **Ubuntu-first investigation report** | ✅ `PROGRAMME_C2_P2_A_UBUNTU_FIRST_INVESTIGATION_REPORT.md` |
| **Database service configuration audit** | ✅ `PROGRAMME_C2_P2_A_DATABASE_SERVICE_CONFIGURATION_AUDIT.md` |
| **Integration test execution audit** | ✅ `PROGRAMME_C2_P2_A_INTEGRATION_TEST_EXECUTION_AUDIT.md` |
| **Ubuntu remediation proposal** | ✅ `PROGRAMME_C2_P2_A_UBUNTU_REMEDIATION_PROPOSAL.md` |
| **Owner decision request** | ✅ `PROGRAMME_C2_P2_A_OWNER_DECISION_REQUEST.md` (current document) |

## 6. Decision Timeline

| Milestone | Target Date |
|---|---|
| **Owner review of all reports** | Upon receipt |
| **Owner decision on remediation path** | Upon review completion |
| **If Option C1 authorized** | Workflow creation and CI trigger |
| **If evidence obtained** | Acceptance criteria update; FINAL_ACCEPTANCE_REPORT.md |
| **If evidence not obtained** | P2-A remains unaccepted; document limitations |

## 7. Stop Condition

This owner decision request is complete. The owner must select one of the three options (C1, C2, or C3) and provide written authorization.

**P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

**No implementation, Git operations, CI reruns, or workflow modifications have been performed** beyond documented investigation reports. This decision request is submitted for owner review and authorization only.

**Stop:** Owner decision required. Review all five produced reports and select Option C1, C2, or C3 for authorization.

---
**No production-readiness or P2-A acceptance claim is authorised by this decision request.**