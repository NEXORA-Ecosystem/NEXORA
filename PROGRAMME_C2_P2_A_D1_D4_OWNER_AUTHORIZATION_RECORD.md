# PROGRAMME C2 P2-A — D1–D4 Final Owner Authorization Record

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 📋 Owner authorization record — all decisions PENDING  

## 1. Purpose

This record documents the explicit owner decisions for the four outstanding Programme C2 P2-A decisions (D1–D4). Per the task instructions, all decisions are initially marked **PENDING** until the owner explicitly selects an option. No decisions are recorded as approved unless the owner supplies an explicit selection.

**P2-A acceptance position**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34 criteria); maintained throughout. No change based on documentation alone.

## 2. D1 — MSVC Environment Remediation

| Field | Content |
|---|---|
| **Exact decision question** | MSVC environment remediation |
| **Original available choices** | **A**: Authorize MSVC environment fix — Install/configure `dlltool.exe` (Windows SDK); enable full `cargo test` execution including test binary linking and test discovery<br>**B**: Proceed without environment fix — Maintain INCONCLUSIVE classification; no new evidence possible; preserve current status<br>**C**: Maintain status quo — Explicit maintenance of INCONCLUSIVE classification; no progress |
| **Owner-selected option** | ⬜ **PENDING** — No owner has supplied an explicit selection |
| **Owner's explicit instruction** | ⬜ Not supplied |
| **Scope authorised** | ⬜ Not applicable (no owner selection) |
| **Scope excluded** | ⬜ Not applicable (no owner selection) |
| **Dependencies and prerequisites** | — (pending owner selection) |
| **Approval status** | ⬜ **PENDING** — Awaiting owner authorization |
| **Date of approval** | ⬜ Not supplied |

**Technical note**: The Windows toolchain limitation (`dlltool.exe` / MSVC environment) must not automatically be treated as the cause of the Ubuntu integration workflow failure. The INCONCLUSIVE root cause classification reflects insufficient evidence from accessible logs, not a confirmed determination. Alternative possibilities (credential configuration, test function panic) remain possible.

---

## 3. D2 — CI Rerun Timing

| Field | Content |
|---|---|
| **Exact decision question** | CI rerun timing |
| **Original available choices** | **A**: Re-trigger after Option A completion — Execute `.github/workflows/ndb-server-integration.yml` after MSVC environment fix; capture full diagnostics and per-engine evidence<br>**B**: Re-trigger without Option A — Execute workflow despite known environment limitation; expect INCONCLUSIVE result; waste CI run credit<br>**C**: Do not re-trigger — Maintain current status; no new runs; P2-A remains UNACCEPTED; avoid wasting run credit |
| **Owner-selected option** | ⬜ **PENDING** — No owner has supplied an explicit selection |
| **Owner's explicit instruction** | ⬜ Not supplied |
| **Scope authorised** | ⬜ Not applicable (no owner selection) |
| **Scope excluded** | ⬜ Not applicable (no owner selection) |
| **Dependencies and prerequisites** | — (pending owner selection; D1 must be resolved first for Option A) |
| **Approval status** | ⬜ **PENDING** — Awaiting owner authorization |
| **Date of approval** | ⬜ Not supplied |

**Prerequisites for a useful rerun** (defined for when owner later selects Option A):
- D1 must have been authorized (MSVC environment fix completed)
- Successful integration-test-target compilation (`cargo test --test ndb_server_integration_tests --no-run` passes, no `E0382` or `unclosed delimiter` errors)
- Verified database-service configuration (PostgreSQL 16, MySQL 8, MariaDB 11 containers healthy; ports 5432/3306/3307 correctly mapped)
- Capability to capture `eprintln!` output and full job logs
- Understanding that a rerun must not be triggered merely to repeat an inconclusive failure

**Rerun must not be triggered merely to repeat an inconclusive failure**. Only if genuine blockage resolution has occurred and evidence obtainment is possible should a rerun be considered.

---

## 4. D3 — P2-A Acceptance Status

| Field | Content |
|---|---|
| **Exact decision question** | P2-A acceptance status |
| **Original available choices** | **A**: Claim acceptance (violates rule) — Assert that P2-A is accepted based on contextual evidence; violate the explicit acceptance rule; would be misleading; break owner trust<br>**B**: Maintain UNACCEPTED (per rule) — Per the acceptance rule documented in C1 and maintained through C2: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions." A green GitHub Actions run without this evidence is insufficient. Only new, independently verifiable evidence may change this status.<br>**C**: Defer decision — Hold P2-A status in abeyance; await future evidence or investigation |
| **Owner-selected option** | ⬜ **PENDING** — No owner has supplied an explicit selection |
| **Owner's explicit instruction** | ⬜ Not supplied |
| **Scope authorised** | ⬜ Not applicable (no owner selection) |
| **Scope excluded** | ⬜ Not applicable (no owner selection) |
| **Dependencies and prerequisites** | — (pending owner selection) |
| **Approval status** | ⬜ **PENDING** — Awaiting owner authorization |
| **Date of approval** | ⬜ Not supplied |

**Acceptance requirement** (preserved regardless of owner selection):
- PostgreSQL 16: Independent evidence of successful NEXORA driver connection, actual SQL execution, and passing assertions
- MySQL 8: Independent evidence of successful NEXORA driver connection, actual SQL execution, and passing assertions
- MariaDB 11: Independent evidence of successful NEXORA driver connection, actual SQL execution, and passing assertions

**Existing UNACCEPTED status** maintained unless documented acceptance requirements are genuinely satisfied for all three engines independently.

---

## 5. D4 — Next Investigation Priority

| Field | Content |
|---|---|
| **Exact decision question** | Next investigation priority |
| **Original available choices** | **A**: MSVC environment fix — Authorize Windows SDK installation; re-run `cargo test --test ndb_server_integration_tests -- --nocapture`; capture diagnostics; re-trigger workflow. Most direct path to evidence obtainment.<br>**B**: Alternative diagnostic approach — Analyze available step summaries in detail; identify failure point without environment fix; may yield partial information but not full three-engine evidence. Limited by inaccessible logs (GitHub API 403/404).<br>**C**: Different remediation — Abort C2 investigation; document findings; maintain P2-A UNACCEPTED; consider C3 or different programme. No new risk; wastes prior investigation effort (6 C2 reports produced). |
| **Owner-selected option** | ⬜ **PENDING** — No owner has supplied an explicit selection |
| **Owner's explicit instruction** | ⬜ Not supplied |
| **Scope authorised** | ⬜ Not applicable (no owner selection) |
| **Scope excluded** | ⬜ Not applicable (no owner selection) |
| **Dependencies and prerequisites** | — (pending owner selection; aligned with D1: Option A requires D1 Option A approval first) |
| **Approval status** | ⬜ **PENDING** — Awaiting owner authorization |
| **Date of approval** | ⬜ Not supplied |

**Evidence expected from each option**:
- **Option A**: If D1 authorized, enables D2 workflow re-trigger; highest probability of producing genuine three-engine integration evidence (PostgreSQL 16 connections, MySQL 8 SQL execution, MariaDB 11 assertions)
- **Option B**: May yield partial diagnostic information from step summaries; limited gain given inaccessible GitHub API logs (403/404); unlikely to produce full three-engine evidence without environment fix
- **Option C**: Abandons current investigation path; documents findings; maintains P2-A UNACCEPTED; considers C3 or different programme; no new risk but wastes prior C2 investigation effort

**Dependencies on D1 and D2**: 
- Option A for D4 requires that D1 Option A has been approved (MSVC environment fix authorized)
- Option A for D4 then enables D2 (workflow re-trigger after environment fix)
- If D1 is not authorized, D4 Option A cannot be actioned

---

## 6. Current Status Summary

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

## 7. Final Instruction

All four decisions are initially marked **PENDING**. The owner must explicitly supply a selection for each decision (Option A, B, or C) for it to be recorded as approved.

Until the owner supplies explicit selections, all decisions remain PENDING and no agent action on implementation, source modification, workflow modification, Git operation, commit, push, or CI trigger will be taken.

**Stop and await owner instructions**. Do not begin implementation.

---
**Final Stop**: Owner authorization record complete. All four decisions PENDING. Awaiting owner explicit selections.

**No production-readiness or P2-A acceptance claim is authorised.**