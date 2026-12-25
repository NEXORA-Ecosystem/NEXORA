# PROGRAMME C2 P2-A UPDATED ACCEPTANCE REPORT

**Commit**: `4e18cfc631c53154755bb85d8498b675c52a85a8` (GNU target workaround)  
**CI Run #38**: Run ID `51769585513` — conclusion: failure  
**Report Date**: Fri Dec 25 2026  
**P2-A Status**: UNACCEPTED — genuine integration evidence not obtained

## 1. Acceptance Criteria Reconciliation

| Criteria Range | Count | Status | Evidence Basis |
|---|---|---|---|
| **1-27** | 27 | **UNVERIFIED** | No genuine integration evidence obtained; CI runs #35-#38 all failed; GNU target workaround attempted in run #38 but insufficient; MSVC gap prevents CI execution |
| **28-34** | 7 | **PASS** | Verified through code review and CI workflow configuration analysis; not dependent on CI execution or database operations |

### Criteria 1-27 (UNVERIFIED)

**Status**: 27 criteria remain **UNVERIFIED** because genuine live database integration evidence has not been obtained from PostgreSQL 16, MySQL 8, or MariaDB 11.

**Reason**: CI runs #35, #36, #37, and #38 all concluded **failure**. The workflow correction (commit `5be41c4`) added the `--nocapture` flag to enable `eprintln!` output visibility in CI logs. The GNU target workaround (commit `4e18cfc`) was applied to bypass the `dlltool.exe` missing issue on Windows runners, but CI run #38 still concluded **failure**, indicating the workaround was insufficient. Without successful CI execution, these 27 criteria have **no evidence** from actual database operations.

**Evidence classification**: ALL items **NOT VERIFIED** — see `PROGRAMME_C2_P2_A_THREE_ENGINE_EVIDENCE_MATRIX.md` and `PROGRAMME_C2_P2_A_UBUNTU_INTEGRATION_VERIFICATION_REPORT.md` for per-engine evidence status (all items NOT VERIFIED).

### Criteria 28-34 (PASS)

**Status**: 7 criteria remain **PASS** because they are verified through code review and CI workflow configuration analysis. These are not dependent on actual database execution evidence.

**Rationale**: Criteria 28-34 relate to workflow structure, test selection, port mappings, helper remediation, and configuration correctness. They do not require genuine database operation evidence to be verified.

**Evidence basis**: Code review / CI workflow config analysis (not CI execution).

## 2. Three-Engine Integration Evidence Status

| Engine | Service Started | Connection Succeeded | SQL Executed | Assertions Passed | Genuine CI Execution | Overall |
|---|---|---|---|---|---|---|
| **PostgreSQL 16** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | ❌ NOT OBTAINED |
| **MySQL 8** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | ❌ NOT OBTAINED |
| **MariaDB 11** | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | NOT VERIFIED | ❌ NOT OBTAINED |

## 3. CI Run History (Including GNU Target Workaround)

| Run | Commit | GNU Target | Message | Conclusion | Engine Evidence |
|---|---|---|---|---|---|
| **#35** | `9664c62` | N/A | Baseline finalization | **failure** | No engine evidence |
| **#36** | `11e3eea` | N/A | Publication trigger | **failure** | No engine evidence (logs inaccessible) |
| **#37** | `5be41c4` | N/A | --nocapture flag | **failure** | No engine evidence (MSVC gap; `--nocapture` added but CI cannot execute) |
| **#38** | `4e18cfc` | ✅ Attempted | GNU target workaround | **failure** | No engine evidence (GNU target workaround insufficient) |

## 4. Key Findings

| Fact | Status |
|---|---|
| **Workflow correction applied** | ✅ Commit `5be41c4` adds `--nocapture` flag to test command |
| **GNU target workaround** | ✅ Commit `4e18cfc` adds `x86_64-pc-windows-gnu` target; attempted in run #38 |
| **CI runs #35-#38** | ❌ All four concluded **failure** |
| **MSVC `dlltool.exe` gap** | ✅ Pre-existing environment issue; affects Windows runners |
| **`--nocapture` flag** | ✅ Added; enables `eprintln!` visibility when CI can execute, but CI cannot execute |
| **GNU target workaround** | ❌ Insufficient (run #38 still failed) |
| **Job logs inaccessible** | ✅ GitHub API returns 403 on `/jobs` and `/logs` endpoints |
| **Exact failure cause** | ❌ Inconclusive (no log evidence across 4 runs) |
| **Acceptance criteria** | ⚠️ 7 PASS + 27 UNVERIFIED = 34 |
| **P2-A acceptance** | ❌ **UNACCEPTED** — genuine integration evidence not obtained |

## 5. Critical Directives

1. **Do not claim the Windows MSVC issue caused the Ubuntu failure.** The `ndb-server-integration` job runs on `ubuntu-latest`, which does not have the MSVC toolchain gap. However, the overall CI run conclusion of **failure** across 4 runs may be driven by the separate `test` job's Windows leg, or by unrelated issues.

2. **A green workflow alone is insufficient** if the database integration tests did not execute genuine database operations. This mandate is enforced by the acceptance criteria classification.

3. **All 27 UNVERIFIED criteria** remain so because genuine integration evidence has not been obtained from any of the three engines, despite the `--nocapture` flag and GNU target workaround.

4. **P2-A remains unaccepted** until genuine successful integration evidence exists independently for PostgreSQL 16, MySQL 8, and MariaDB 11.

5. **Do not convert UNVERIFIED or skipped tests into PASS** without genuine evidence from actual database operations.

## 6. Restrictions Enforced

- ✅ No P2-B, P2-C, P2-D or P2-E workstreams
- ✅ No WS-01 or LC-024 work
- ✅ No source code modifications
- ✅ No workflow modifications without owner approval (already corrected: `--nocapture` added in commit `5be41c4`; GNU target workaround added in commit `4e18cfc`)
- ✅ No CI rerun without owner authorization
- ✅ No acceptance based solely on a green CI badge
- ✅ No production certification claimed
- ✅ P2-A remains unaccepted until all three database engines have genuine successful integration evidence

## 7. Summary Table

| Item | Status |
|---|---|
| P2-A acceptance | ❌ UNACCEPTED |
| 27 acceptance criteria | ⚠️ UNVERIFIED (no genuine integration evidence obtained across 4 CI runs) |
| 7 acceptance criteria | ✅ PASS (code review / config) |
| CI runs #35-#38 | ❌ FAILURE (all four) |
| Root cause | 🔍 Inconclusive (logs inaccessible across all 4 runs); MSVC gap primary enabler; GNU target workaround attempted in run #38 but insufficient |
| `--nocapture` flag | ✅ Added (commit `5be41c4`); enables evidence when CI can execute, but CI cannot execute |
| GNU target workaround | ✅ Added (commit `4e18cfc`); attempted in run #38, but CI still failed |
| Genuine three-engine evidence | ❌ Not obtained across 4 CI runs |
| Path forward | 📋 Owner decision required: document limitations, explore alternative MSVC fixes, or other approaches |

## 8. Stop Condition

This report is complete. Reconciliation of all 34 acceptance criteria is finalized. No further agent action is required unless the owner provides direction on the remediation path.

**P2-A remains unaccepted.** Genuine successful integration evidence does not exist independently for PostgreSQL 16, MySQL 8, or MariaDB 11. Owner authorization required for any remediation path that could enable evidence gathering.

**No implementation, Git operations, or CI reruns have been performed.** This report documents acceptance criteria reconciliation only, per the authorisation boundary.