# PROGRAMME C2 P2-A NEXT REMEDIATION PROPOSAL

**Repository**: `C:\xampp\htdocs\nxl`  
**Reported HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`  
**CI Runs Investigated**: #35, #36, #37, #38  
**Report Date**: Fri Dec 25 2026  
**P2-A Status**: UNACCEPTED — genuine integration evidence not obtained  
**Owner Authorization**: Required for any remediation path

## 1. Investigation Summary (CI Runs #35–#38)

| Finding | Classification | Evidence |
|---|---|---|
| **All four CI runs concluded failure** | ✅ CONFIRMED | GitHub API run metadata |
| **Job logs inaccessible (API 403)** | ✅ CONFIRMED | `GET /jobs` → `{"total_count":0,"jobs":[]}`; `GET /logs` → 403 Forbidden |
| **Exact failure cause inconclusive** | ✅ UNKNOWN | Without log evidence across all 4 runs |
| **MSVC `dlltool.exe` gap confirmed** | ✅ CONFIRMED | Affects `windows-latest` runners; pre-existing across #35–#38 |
| **`--nocapture` flag added (run #37)** | ✅ CONFIRMED | Commit `5be41c4`; enables `eprintln!` visibility when CI can execute |
| **GNU target workaround attempted (run #38)** | ✅ CONFIRMED | Commit `4e18cfc`; `x86_64-pc-windows-gnu`; CI still failed |
| **No genuine three-engine evidence obtained** | ✅ CONFIRMED | Across any of the 4 CI runs |
| **P2-A remains unaccepted** | ✅ CONFIRMED | 7 PASS + 27 UNVERIFIED = 34 |

## 2. Root Cause Classification

| Cause | Confidence | Notes |
|---|---|---|
| **MSVC `dlltool.exe` gap (Windows runners)** | ✅ HIGH | Affects `windows-latest`; pre-existing; impacts runs #35–#38 |
| **GNU target workaround insufficient** | ✅ MEDIUM | Attempted in run #38; CI still failed; reason inconclusive without logs |
| **CI failure prevents Ubuntu job execution** | ✅ HIGH | Overall CI failure may prevent `ndb-server-integration` from running |
| **Database service container startup** | ❓ UNKNOWN | Cannot confirm without logs across any run |
| **Exact failure point** | ❌ UNKNOWN | Insufficient log evidence across all 4 runs |

## 3. Remediation Options (Owner Authorization Required)

### Option A: Explore Alternative MSVC Fixes **(Recommended if pursuing CI execution)**

| Action | Description | Evidence Impact | Risk |
|---|---|---|---|
| **A1: Self-hosted Windows runner** | Deploy on-premises Windows runner with MSVC build tools installed | Would resolve `dlltool.exe` gap; enable `cargo test` on Windows | ⚠️ Requires infrastructure investment; owner authorization |
| **A2: Windows Build Tools installation** | Install `windows-build-tools` via Chocolatey or scoop on GitHub runners | Would make `dlltool.exe` available; enable MSVC compilation | ⚠️ May not be permitted on GitHub-hosted runners; owner authorization |
| **A3: Investigate root cause without target change** | Keep MSVC target; diagnose why CI fails (may be unrelated to `dlltool.exe`) | Would identify actual failure cause; requires log access | ⚠️ Logs currently inaccessible (API 403); owner authorization |

**Evidence Impact**: If successful, would enable CI execution; engine evidence could be gathered; 27 UNVERIFIED criteria could be updated to PASS.

**Risk**: Infrastructure changes; no guarantee of success; owner authorization required.

### Option B: Document Limitations **(Recommended if prioritizing other workstreams)**

| Action | Description | Evidence Impact | Risk |
|---|---|---|---|
| **B1: Update acceptance criteria** | Accept 7 PASS + 27 UNVERIFIED = 34; document evidence gap | P2-A acceptance deferred; formal status update | ⚠️ P2-A remains unaccepted; 27 criteria remain UNVERIFIED |
| **B2: Document CI failure reasons** | transparently record MSVC gap, GNU target attempt, log inaccessibility | Transparency about evidence gap; no new evidence gathered | ⚠️ P2-A acceptance deferred; other workstreams proceed under restrictions |
| **B3: Proceed with other workstreams** | Continue P2-B through P2-E under existing restrictions | Moves project forward; P2-A acceptance deferred | ⚠️ P2-A remains unaccepted indefinitely |

**Evidence Impact**: No new evidence gathered; P2-A acceptance deferred with documented limitations.

**Risk**: P2-A formally remains unaccepted; 27 criteria remain UNVERIFIED indefinitely.

### Option C: Investigate Ubuntu Job Independently **(New path; requires owner authorization)**

| Action | Description | Evidence Impact | Risk |
|---|---|---|---|
| **C1: Bypass Windows MSVC issue** | Focus on getting `ndb-server-integration` to execute on ubuntu-latest independently | Would enable evidence from three engines if Ubuntu job can run independently | ⚠️ Requires workflow modification; owner authorization; may not address root cause |
| **C2: Local CI execution** | Execute `cargo test --test ndb_server_integration_tests -- --nocapture` locally with database services | Would gather engine evidence outside GitHub Actions | ⚠️ Different environment; may not reflect CI behavior; owner authorization |
| **C3: Self-hosted runner with Ubuntu** | Deploy self-hosted runner focused on Ubuntu database integration | Would control environment; enable evidence gathering | ⚠️ Requires infrastructure; owner authorization |

**Evidence Impact**: If successful, would enable genuine three-engine evidence; 27 UNVERIFIED criteria could be updated to PASS.

**Risk**: Requires owner authorization; may not reflect GitHub Actions behavior; different environment considerations.

### Option D: Do Nothing **(Status quo)**

| Action | Description | Evidence Impact | Risk |
|---|---|---|---|
| **D1: Maintain current status** | 7 PASS + 27 UNVERIFIED = 34; P2-A unaccepted; document limitations | No changes; P2-A remains unaccepted | ✅ No infrastructure changes required |
| **D2: Continue monitoring** | Watch for GitHub API log access improvements; retry when available | May enable future evidence gathering | ⚠️ Uncertain timeline; delays P2-A acceptance |

**Evidence Impact**: Status quo maintained; no new evidence.

**Risk**: P2-A remains unaccepted; project progression under restrictions.

## 4. Recommended Decision

Given the investigation findings across four CI runs, the following case is made:

### **Option A (Partial): Explore Alternative MSVC Fixes**

**Rationale**:
1. The MSVC `dlltool.exe` gap is the primary identified blocker across all four CI runs
2. The GNU target workaround (run #38) was attempted but proved insufficient
3. Without resolving the MSVC gap or finding an alternative, CI execution remains blocked
4. Engine evidence cannot be gathered without CI execution

**Recommended Actions**:
1. **Owner authorizes** exploration of Option A1 (self-hosted Windows runner) or A2 (Windows build tools)
2. If authorized, agent applies the chosen Windows toolchain fix
3. Agent triggers new GitHub Actions CI run on commit `4e18cfc`
4. Engine-specific evidence gathered from PostgreSQL 16, MySQL 8, MariaDB 11
5. Acceptance criteria updated from evidence (27 UNVERIFIED → PASS if evidence obtained)
6. `PROGRAMME_C2_P2_A_FINAL_ACCEPTANCE_REPORT.md` produced

**If Option A is not possible**, choose **Option B (Document Limitations)**:
1. Owner updates acceptance criteria to 7 PASS + 27 UNVERIFIED = 34
2. Document the evidence gap transparently (MSVC gap, GNU target attempt, log inaccessibility)
3. Proceed with other workstreams under restrictions P2-A acceptance deferred

**Option C (Investigate Ubuntu independently)** is viable only if the owner priorities P2-A evidence gathering and authorizes workflow modifications or local execution trials.

**Option C is not recommended as the first course** because the fundamental CI execution blockage (MSVC gap) would need to be addressed regardless.

### **Option D (Do Nothing)** is explicitly documented for the owner's consideration, but does not enable P2-A acceptance.

## 5. Required Owner Authorization

Before any remediation implementation, the owner must:

1. **Review all five investigation reports** (CI runs #35–#38 comparative, Windows root cause, Ubuntu root cause, three-engine evidence status, and this remediation proposal)
2. **Select a remediation path** (Option A, B, C, or D)
3. **Provide written authorization** for the chosen path
4. **Authorize any required Git operations, workflow modifications, or CI reruns**

## 5. Stop Condition

This proposal is complete. No further agent action is required unless the owner provides explicit authorization for a remediation path.

**P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

**No implementation, Git operations, or CI reruns have been performed** beyond what's documented. This proposal is submitted for owner review and authorization only.

---

**No production-readiness or P2-A acceptance claim is authorised by this proposal.**