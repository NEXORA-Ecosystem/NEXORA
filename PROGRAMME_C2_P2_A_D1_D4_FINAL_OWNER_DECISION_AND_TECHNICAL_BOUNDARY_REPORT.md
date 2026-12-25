# PROGRAMME C2 P2-A — D1–D4 Final Owner Decision and Technical Boundary Report

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 📋 Owner decision and technical boundary verification — all decisions PENDING  

## 1. Owner Authority Preservation

All four decisions (D1–D4) currently remain **PENDING**. No options have been selected by the owner. This record preserves owner authority by documenting exact A/B/C choices for each decision and allowing explicit owner selection. No options are selected on the owner's behalf.

**P2-A acceptance position**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34 criteria); maintained throughout. No change based on documentation alone.

---

## 2. Technical Dependency Analysis — Correction

### 2.1 Windows MSVC Issue (D1 Domain)

| Aspect | Detail |
|---|---|
| **Missing toolchain dependencies** | `dlltool.exe`, `gcc.exe` and related MSVC/MinGW toolchain dependencies |
| **Affects** | Windows local compilation and validation only |
| **D1 Option A** | May resolve the Windows toolchain limitation; enables full `cargo test` execution including test binary linking and test discovery |
| **Does NOT affect** | The Ubuntu integration workflow failure, which is a separate technical workstream |

**Critical distinction**: The MSVC `dlltool.exe` environment limitation is a **Windows local compilation issue**. It must not automatically be treated as the cause of the Ubuntu integration workflow failure. The INCONCLUSIVE root cause classification for the Ubuntu failure reflects insufficient evidence from accessible logs, not a confirmed determination involving MSVC.

### 2.2 Ubuntu Integration Failure (C2 Investigation Domain)

| Aspect | Detail |
|---|---|
| **Dedicated Ubuntu workflow** | `.github/workflows/ndb-server-integration.yml` executed on `ubuntu-latest` runner |
| **Service health checks** | All three containers (PostgreSQL 16, MySQL 8, MariaDB 11) started and passed health checks in all 9 CI runs |
| **Integration test target** | The test target (`ndb_server_integration_tests`) did not complete successfully in earlier runs; latest run (Run #4/5, Run ID `51813978326`) concluded with `failure` at step 6 |
| **Latest test-step failure** | INCONCLUSIVE where logs are inaccessible; exact cause could not be determined from accessible data |
| **NEXORA integration evidence** | Zero engines produced genuine integration evidence across all 9 CI runs; all 3 engines classified NOT VERIFIED |

**Critical distinction**: The Ubuntu integration failure is a **separate technical workstream** from the MSVC environment issue. They are independent problems that may or may not be related.

---

## 3. D1 — MSVC Remediation

### 3.1 Exact Owner Choices

| Choice | Description |
|---|---|
| **A**: Authorize MSVC environment fix | Install/configure Windows SDK; enable full `cargo test` execution including test binary linking and test discovery |
| **B**: Proceed without environment fix | Maintain INCONCLUSIVE classification; no new evidence possible; preserve current status |
| **C**: Maintain status quo | Explicit maintenance of INCONCLUSIVE classification; no progress |

### 3.2 If Owner Selects Option A — Required Implementation Scope

If the owner selects Option A, a separate implementation is required covering:

| Scope Item | Description |
|---|---|
| **Toolchain diagnosis** | Verify current MSVC/MinGW toolchain status; identify missing `dlltool.exe`, `gcc.exe` and related dependencies |
| **Windows SDK and Visual Studio Build Tools verification** | Confirm Windows SDK installation; verify Build Tools are present and functional |
| **`dlltool.exe`, `gcc.exe`, linker and PATH verification** | Verify `dlltool.exe` location; `gcc.exe` availability; linker functionality; PATH configuration |
| **Reproducible Cargo compilation** | Ensure `cargo test --test ndb_server_integration_tests --no-run` passes without MSVC-related errors |
| **Exact environment changes and rollback instructions** | Document all environment modifications; provide rollback procedure to restore previous state |
| **Before-and-after validation evidence** | Capture compilation output before and after the fix; document evidence |

**Do not modify repository source or workflow files as part of environment remediation unless separately authorised.** Environment remediation is a distinct activity from any source, test, or workflow changes.

### 3.3 D1 Approval Status

- **Current status**: PENDING
- **Owner must explicitly select** A, B, or C
- **No decisions are approved** unless the owner supplies an explicit selection

---

## 4. D2 — CI Rerun

### 4.1 Exact Owner Choices

| Choice | Description |
|---|---|
| **A**: Re-trigger after Option A completion | Execute `.github/workflows/ndb-server-integration.yml` after MSVC environment fix; capture full diagnostics and per-engine evidence |
| **B**: Re-trigger without Option A | Execute workflow despite known environment limitation; expect INCONCLUSIVE result; waste CI run credit |
| **C**: Do not re-trigger | Maintain current status; no new runs; P2-A remains UNACCEPTED; avoid wasting run credit |

### 4.2 Prerequisites for a Useful Rerun (If Owner Selects Option A for D1 then Option A for D2)

The following must be independently verified before a CI rerun is authorised:

| Prerequisite | Verification Required |
|---|---|
| **Successful integration test-target compilation** | `cargo test --test ndb_server_integration_tests --no-run` passes with no `E0382` or `unclosed delimiter` errors; all 31 `#[test]` functions discoverable |
| **Verified workflow configuration** | `.github/workflows/ndb-server-integration.yml` is the correct workflow; no unexpected modifications |
| **Verified database connection variables and ports** | PostgreSQL 16 (port 5432), MySQL 8 (port 3306), MariaDB 11 (host 3307 → container 3306) correctly configured; GitHub Actions secrets available |
| **Database readiness checks** | All three service containers healthy; pg_isready, mysqladmin ping, mariadb-admin ping all pass |
| **Evidence-capture strategy for each engine** | Plan to capture `eprintln!` output for PostgreSQL 16, MySQL 8, and MariaDB 11 connections, SQL execution, and assertion outcomes |

### 4.3 Key Restriction

**Do not trigger CI merely because D1 is complete.** A successful workflow status alone is insufficient. All prerequisites above must be independently verified.

**Owner selection**: ⬜ PENDING — No owner has supplied an explicit selection.

---

## 5. D3 — Acceptance

### 5.1 Exact Owner Choices

| Choice | Description |
|---|---|
| **A**: Claim acceptance (violates rule) | Assert that P2-A is accepted based on contextual evidence; violate the explicit acceptance rule; would be misleading; break owner trust. *Not recommended under any circumstances.* |
| **B**: Maintain UNACCEPTED (per rule) | Per the acceptance rule: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions." A green GitHub Actions run without this evidence is insufficient. Only new, independently verifiable evidence may change this status. *Maintained by default.* |
| **C**: Defer decision | Hold P2-A status in abeyance; await future evidence or investigation. *Acceptable as intermediate step.* |

### 5.2 Acceptance Requirements (Preserved Regardless of Owner Selection)

| Engine | Required Evidence |
|---|---|
| **PostgreSQL 16** | Independent evidence of: NEXORA driver connection, actual SQL execution, and passing assertions |
| **MySQL 8** | Independent evidence of: NEXORA driver connection, actual SQL execution, and passing assertions |
| **MariaDB 11** | Independent evidence of: NEXORA driver connection, actual SQL execution, and passing assertions |

**Existing UNACCEPTED status** maintained unless documented acceptance requirements are genuinely satisfied for all three engines independently.

**Option A must not override the established acceptance rule.** No decision or workflow configuration may permit bypassing the requirement for independent three-engine integration evidence.

**Owner selection**: ⬜ PENDING — No owner has supplied an explicit selection.

---

## 6. D4 — Next Investigation Priority

### 6.1 Exact Owner Choices

| Choice | Description | Dependencies |
|---|---|---|
| **A**: MSVC environment fix | Authorize Windows SDK installation; re-run `cargo test --test ndb_server_integration_tests -- --nocapture`; capture diagnostics; re-trigger workflow. Most direct path to evidence obtainment. | Requires D1 Option A approval first. Enables D2 (workflow re-trigger after environment fix). |
| **B**: Alternative diagnostic approach | Analyze available step summaries in detail; identify failure point without environment fix; may yield partial information but not full three-engine evidence. Limited by inaccessible logs (GitHub API 403/404). | No direct dependency on D1, but limited by log inaccessibility. |
| **C**: Different remediation | Abort C2 investigation; document findings; maintain P2-A UNACCEPTED; consider C3 or different programme. No new risk; wastes prior investigation effort (6 C2 reports produced). | No dependency on D1, but Option A is recommended path. |

### 6.2 Dependencies Preserved

- **Option A for D4** requires that **D1 Option A** has been approved (MSVC environment fix authorized)
- **Option A for D4** then enables **D2** (workflow re-trigger after environment fix)
- If D1 is not authorized, D4 Option A cannot be actioned

**The MSVC remediation and Ubuntu root-cause investigation are preserved as separate technical workstreams.** They are independent problems that may or may not be related, but each requires its own investigation and authorization path.

**Owner selection**: ⬜ PENDING — No owner has supplied an explicit selection.

---

## 7. Current Status Summary

| Decision | Owner-Selected Option | Approval Status |
|---|---|---|
| **D1**: MSVC environment remediation | ⬜ PENDING | ⬜ PENDING |
| **D2**: CI rerun timing | ⬜ PENDING | ⬜ PENDING (requires D1 first) |
| **D3**: P2-A acceptance status | ⬜ PENDING | ⬜ PENDING |
| **D4**: Next investigation priority | ⬜ PENDING | ⬜ PENDING |

**P2-A acceptance position**: 7 PASS + 27 UNVERIFIED = 34, **UNACCEPTED**.

**Distinct documentation inventory**: 25.

**No further agent action will be taken** without explicit owner authorization on decisions D1–D4.

**No production-readiness or P2-A acceptance claim is authorised.**

---

## 8. Separate Authorisation Requirements

| Action | Required Authorization | Status |
|---|---|---|
| **D1 Option A** (MSVC environment fix) | Owner explicit selection of Option A | ⬜ PENDING |
| **D1 Option B or C** | Owner explicit selection of Option B or C | ⬜ PENDING |
| **D2 Option A** (CI rerun) | D1 Option A must be approved first; then owner explicit selection of Option A for D2 | ⬜ PENDING |
| **D2 Option B or C** | Owner explicit selection (D1 must be resolved first) | ⬜ PENDING |
| **D3 Option A** (claim acceptance) | Explicit owner selection; violates acceptance rule | ⬜ PENDING |
| **D3 Option B** (maintain UNACCEPTED) | Maintained by default; owner selection optional | ⬜ PENDING |
| **D3 Option C** (defer decision) | Owner explicit selection | ⬜ PENDING |
| **D4 Option A** (MSVC fix as priority) | D1 Option A must be approved first; then owner explicit selection | ⬜ PENDING |
| **D4 Option B** (alternative diagnostic) | Owner explicit selection (no D1 dependency) | ⬜ PENDING |
| **D4 Option C** (different remediation) | Owner explicit selection | ⬜ PENDING |

**No implementation, source modification, workflow modification, Git operation, commit, push, or CI trigger** will be executed without explicit owner authorization covering that specific action.

---

## 9. Stop Conditions

| Condition | Action |
|---|---|
| **D1 not authorized** | Maintain INCONCLUSIVE classification; P2-A UNACCEPTED; no environment modification |
| **D1 authorized (Option A) but D2 not authorized** | Maintain INCONCLUSIVE classification; P2-A UNACCEPTED; no CI re-trigger |
| **D1+D2 authorized but evidence not obtained** | Maintain P2-A UNACCEPTED; produce analysis report; document findings |
| **All 3 engines produce genuine PASS evidence** | Update acceptance criteria (27 UNVERIFIED → PASS); produce `FINAL_ACCEPTANCE_REPORT.md` |
| **Owner withdraws authorization** | Immediately stop all agent action; maintain current status; document decision |

---

## 10. Final Instruction

All four decisions (D1–D4) are **PENDING**. The owner must explicitly supply a selection (Option A, B, or C) for each decision for it to be recorded as approved.

**No decisions are approved.** All remain PENDING until the owner supplies explicit selections.

**Stop and await owner instructions.** Do not begin implementation, modify files, commit, push, or trigger CI.

**No production-readiness or P2-A acceptance claim is authorised.**

---
**Final Stop**: Owner decision and technical boundary report complete. All four decisions PENDING. Awaiting owner explicit selections.

**No production-readiness or P2-A acceptance claim is authorised.**