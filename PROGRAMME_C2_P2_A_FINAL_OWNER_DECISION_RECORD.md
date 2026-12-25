# PROGRAMME C2 P2-A — Final Owner Decision Record

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 📋 Owner decision record — P2-A remains UNACCEPTED  

## 1. Purpose

This record preserves the four owner decisions (D1–D4) as originally defined in `PROGRAMME_C2_P2_A_C2_OWNER_DECISION_REQUEST.md`, with their exact wording, available choices, and recommendations clearly separated from actual owner approvals. No decision is recorded as approved unless the owner explicitly selects it.

**P2-A acceptance position**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34 criteria); maintained throughout. No change based on documentation alone.

## 2. D1 — MSVC Environment Remediation

| Field | Content |
|---|---|
| **Decision identifier** | D1 |
| **Decision question** | MSVC environment remediation |
| **Original wording (from `PROGRAMME_C2_P2_A_C2_OWNER_DECISION_REQUEST.md`)** | "D1: MSVC Environment Issue Resolution — Options: A: Authorize MSVC environment fix; B: Proceed without environment fix; C: Maintain status quo" |
| **Available choices** | **A**: Authorize MSVC environment fix — Install/configure `dlltool.exe` (Windows SDK); enable full `cargo test` execution including test binary linking and test discovery<br>**B**: Proceed without environment fix — Maintain INCONCLUSIVE classification; no new evidence possible; preserve current status<br>**C**: Maintain status quo — Explicit maintenance of INCONCLUSIVE classification; no progress |
| **Technical consequences** | **A**: Enables full `cargo test` execution; resolves the likely root cause (MSVC `dlltool.exe` environment issue); makes evidence obtainment possible<br>**B**: Maintains INCONCLUSIVE classification; no new evidence possible; P2-A remains UNACCEPTED<br>**C**: Same as B; explicit maintenance of INCONCLUSIVE classification |
| **Risks** | **A**: ⚠️ Requires Windows SDK toolchain installation; environment modification risk; potential for unexpected compilation behavior<br>**B**: ❌ Perpetuates inability to obtain genuine three-engine evidence; P2-A remains UNACCEPTED<br>**C**: ⚠️ No progress; P2-A remains UNACCEPTED indefinitely |
| **Benefits** | **A**: ✅ Enables genuine three-engine evidence obtainment; ✅ Most direct path to potential P2-A acceptance<br>**B**: ⚠️ Status quo maintained; no new evidence<br>**C**: ⚠️ No progress |
| **Recommended choice** | **A: Authorize MSVC environment fix** | Most direct path to obtaining genuine three-engine integration evidence. The test target corrections are already published to `origin/main`; the blocking factor is the execution environment. |
| **Owner approval status** | ⬜ **NOT APPROVED** — No owner has explicitly selected this choice<br>✅ Recommendation only; does not constitute approval |
| **Dependencies** | Owner authorization for Windows SDK installation; PATH configuration for `dlltool.exe` and related tools; verification that `cargo test --test ndb_server_integration_tests --no-run` passes |
| **Approval gate** | **Gate 1**: Owner must explicitly select Option A or B or C. Until then, D1 is unapproved and no agent action on environment modification will be taken. |
| **Actions requiring separate approval** | — Windows SDK installation<br>— `dlltool.exe` PATH configuration<br>— Verification cargo test command<br>— Workflow re-trigger (requires D1 approval + D2 authorization) |

---

## 3. D2 — Timing and Conditions for a Dedicated CI Rerun

| Field | Content |
|---|---|
| **Decision identifier** | D2 |
| **Decision question** | Timing and conditions for a dedicated CI rerun |
| **Original wording (from `PROGRAMME_C2_P2_A_C2_OWNER_DECISION_REQUEST.md`)** | "D2: Re-Trigger Workflow Timing — Options: A: Re-trigger after Option A completion; B: Re-trigger without Option A; C: Do not re-trigger" |
| **Available choices** | **A**: Re-trigger after Option A completion — Execute `.github/workflows/ndb-server-integration.yml` after MSVC environment fix; capture full diagnostics and per-engine evidence<br>**B**: Re-trigger without Option A — Execute workflow despite known environment limitation; expect INCONCLUSIVE result; waste CI run credit<br>**C**: Do not re-trigger — Maintain current status; no new runs; P2-A remains UNACCEPTED; avoid wasting run credit |
| **Technical consequences** | **A**: ✅ Only path to obtain genuine three-engine integration evidence; captures full diagnostics after MSVC fix; potential P2-A acceptance if all 3 engines PASS<br>**B**: ❌ Will likely reproduce INCONCLUSIVE finding; no new evidence; wastes CI run credit; confirms existing classification<br>**C**: ⚠️ Maintains current status; no new runs; P2-A remains UNACCEPTED; avoids wasting run credit |
| **Risks** | **A**: ⚠️ Depends on Option A completion; workflow may again fail; if fails, must classify as INCONCLUSIVE and decide on further action<br>**B**: ❌ Wastes CI run credit; no new information; confirms INCONCLUSIVE finding<br>**C**: ⚠️ No progress; maintains status quo; avoids wasted runs but delays evidence obtainment |
| **Benefits** | **A**: ✅ Enables evidence obtainment; ✅ Potential P2-A acceptance if all 3 engines PASS<br>**B**: ⚠️ Confirms existing INCONCLUSIVE classification<br>**C**: ✅ Avoids wasted CI run credit; maintains status quo |
| **Recommended choice** | **A: Re-trigger after Option A completion** | This is the only path that can produce genuine three-engine integration evidence, which is the prerequisite for P2-A acceptance per the owner's acceptance rule. |
| **Owner approval status** | ⬜ **NOT APPROVED** — No owner has explicitly selected this choice<br>✅ Recommendation only; does not constitute approval. Only activates after D1 Option A is approved. |
| **Dependencies** | Completion of D1 (MSVC environment fix authorized); access to GitHub Actions workflow re-trigger; capability to capture full job logs and `eprintln!` output |
| **Approval gate** | **Gate 2**: Owner must explicitly select Option A, B, or C for D2. If Option A is selected, it requires that D1 Option A has already been approved. If D1 is not approved, D2 cannot be actioned. |
| **Actions requiring separate approval** | — GitHub Actions workflow re-trigger<br>— Log capture and diagnostic collection<br>— Engine evidence classification (PASS/PARTIAL/NOT VERIFIED per engine) |

---

## 4. D3 — P2-A Acceptance Status

| Field | Content |
|---|---|
| **Decision identifier** | D3 |
| **Decision question** | P2-A acceptance status |
| **Original wording (from `PROGRAMME_C2_P2_A_C2_OWNER_DECISION_REQUEST.md`)** | "D3: P2-A Acceptance Claim — Options: A: Claim acceptance (violates rule); B: Maintain UNACCEPTED (per rule); C: Defer decision" |
| **Available choices** | **A**: Claim acceptance (violates rule) — Assert that P2-A is accepted based on contextual evidence; violate the explicit acceptance rule; would be misleading; break owner trust<br>**B**: Maintain UNACCEPTED (per rule) — Per the acceptance rule documented in C1 and maintained through C2: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions." A green GitHub Actions run without this evidence is insufficient. Only new, independently verifiable evidence may change this status.<br>**C**: Defer decision — Hold P2-A status in abeyance; await future evidence or investigation |
| **Technical consequences** | **A**: ❌ Violates explicit acceptance rule; ❌ Inappropriate claim without new evidence; ❌ Breaks owner trust; ❌ Not recommended under any circumstances<br>**B**: ✅ Consistent with all available evidence; ✅ Honest classification; ✅ Maintains programme integrity; ✅ P2-A remains UNACCEPTED (7 PASS + 27 UNVERIFIED = 34)<br>**C**: ⚠️ Holds P2-A status in abeyance; ✅ Keeps options open; ⚠️ Delays decision; ✅ Acceptable as intermediate step |
| **Risks** | **A**: ❌ Breaks owner trust; ❌ Inappropriate claim without new evidence; ❌ Violates the foundational acceptance rule of the programme<br>**B**: ❌ P2-A remains UNACCEPTED (but this is the correct per the rule); ❌ No change in status<br>**C**: ⚠️ Delays final decision; ✅ Keeps options open; ⚠️ May create uncertainty about programme status |
| **Benefits** | **A**: ❌ Not recommended under any circumstances; would constitute an unauthorized acceptance claim<br>**B**: ✅ Consistent with all available evidence; ✅ Honest classification; ✅ Maintains programme integrity<br>**C**: ✅ Keeps options open for future evidence; ✅ No immediate wrong action |
| **Recommended choice** | **B: Maintain UNACCEPTED (per rule)** | Per the explicit acceptance rule: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions." A green GitHub Actions run without this evidence is insufficient. Only new, independently verifiable evidence may change this status. |
| **Owner approval status** | ⬜ **NOT APPROVED** — No owner has explicitly selected this choice<br>✅ This is the current maintained status; no owner action required to maintain it. The status is preserved by default unless owner selects Option A or C. |
| **Dependencies** | — No dependencies; this decision is self-contained based on the acceptance rule. The status is maintained by default. |
| **Approval gate** | **Gate 3**: Owner must explicitly select Option A (claim acceptance, violates rule), Option B (maintain UNACCEPTED, preserves current status), or Option C (defer decision). If Option B is selected (or no action is taken), the status is maintained. If Option A or C is selected, the status changes accordingly. |
| **Actions requiring separate approval** | — Acceptance criteria update (only if all 3 engines produce genuine PASS evidence — strictly prohibited without evidence)<br>— Production-readiness or release-certification claims (strictly prohibited without new evidence)<br>— Any claim of P2-A acceptance without independent three-engine integration evidence |

---

## 5. D4 — Next Investigation Priority

| Field | Content |
|---|---|
| **Decision identifier** | D4 |
| **Decision question** | Next investigation focus |
| **Original wording (from `PROGRAMME_C2_P2_A_C2_OWNER_DECISION_REQUEST.md`)** | "D4: Next Investigation Focus — Options: A: MSVC environment fix; B: Alternative diagnostic approach; C: Different remediation" |
| **Available choices** | **A**: MSVC environment fix — Authorize Windows SDK installation; re-run `cargo test --test ndb_server_integration_tests -- --nocapture`; capture diagnostics; re-trigger workflow. Most direct path to evidence obtainment.<br>**B**: Alternative diagnostic approach — Analyze available step summaries in detail; identify failure point without environment fix; may yield partial information but not full three-engine evidence. Limited by inaccessible logs (GitHub API 403/404).<br>**C**: Different remediation — Abort C2 investigation; document findings; maintain P2-A UNACCEPTED; consider C3 or different programme. No new risk; wastes prior investigation effort (6 C2 reports produced). |
| **Technical consequences** | **A**: ✅ Most direct path to obtaining genuine three-engine integration evidence; enables D2 re-trigger and has the highest probability of producing evidence<br>⚠️ Requires Windows SDK; environment modification<br>**B**: ⚠️ Limited by inaccessible logs (GitHub API 403/404); may identify failure point without environment fix; may yield partial information but not full evidence<br>**C**: ⚠️ Abandons current investigation path; ✅ No new risk; ✅ Documents findings; maintains P2-A UNACCEPTED; ⚠️ Wastes prior investigation effort (6 C2 reports produced) |
| **Risks** | **A**: ⚠️ Windows SDK installation risk; but this is manageable; the risk of NOT resolving (perpetuating INCONCLUSIVE and P2-A UNACCEPTED) is greater<br>**B**: ⚠️ May yield partial information; unlikely to produce full three-engine evidence without environment fix<br>**C**: ⚠️ Wastes 6 C2 reports of investigation effort; no new evidence; maintains status quo |
| **Benefits** | **A**: ✅ Most efficient path to evidence obtainment; ✅ Enables D2 re-trigger; ✅ Highest probability of producing genuine three-engine evidence<br>**B**: ⚠️ May yield some diagnostic information; limited gain given inaccessible logs<br>**C**: ✅ No additional risk; ✅ Maintains current classification; ✅ Abandons path if owner prefers different focus |
| **Recommended choice** | **A: MSVC environment fix** | This is the most efficient path to obtaining genuine three-engine integration evidence. It enables D2 re-trigger and has the highest probability of producing evidence that could change P2-A acceptance. |
| **Owner approval status** | ⬜ **NOT APPROVED** — No owner has explicitly selected this choice<br>✅ Recommendation only; does not constitute approval. Aligned with D1 Option A. |
| **Dependencies** | Owner authorization for D1 Option A (MSVC environment fix); access to Windows toolchain; verification that `cargo test --test ndb_server_integration_tests --no-run` passes after fix |
| **Approval gate** | **Gate 4**: Owner must explicitly select Option A, B, or C for D4. If Option A is selected, it requires that D1 Option A has already been approved. If D1 is not approved, D4 Option A cannot be actioned. |
| **Actions requiring separate approval** | — MSVC environment fix (Windows SDK installation)<br>— Post-fix verification cargo test command<br>— Workflow re-trigger (D2 Gate 2)<br>— Engine evidence classification (PASS/PARTIAL/NOT VERIFIED per engine) |

---

## 6. Decision Record Integrity

| Check | Status |
|---|---|
| **D1 original wording preserved** | ✅ Exactly as in owner decision request |
| **D2 original wording preserved** | ✅ Exactly as in owner decision request |
| **D3 original wording preserved** | ✅ Exactly as in owner decision request |
| **D4 original wording preserved** | ✅ Exactly as in owner decision request |
| **All choices preserved for each decision** | ✅ A/B/C options present for each |
| **Recommendations distinguished from approvals** | ✅ Each recommendation marked "✅ Recommendation only; does not constitute approval" |
| **Owner approval status marked ⬜ NOT APPROVED** | ✅ For all decisions; no owner has explicitly selected a choice |
| **Current P2-A status maintained** | ✅ UNACCEPTED (7 PASS + 27 UNVERIFIED = 34) |
| **No decision recorded as approved** | ✅ Unless owner explicitly selects a choice |

---

## 6. Current Status Summary

| Decision | Current Status | Owner Action Required |
|---|---|---|
| **D1: MSVC environment remediation** | ⬜ Pending owner selection | Owner must select A, B, or C |
| **D2: CI rerun timing** | ⬜ Pending owner selection (requires D1 first) | Owner must select A, B, or C after D1 |
| **D3: P2-A acceptance status** | ✅ Maintained as UNACCEPTED | No action needed; maintained by default |
| **D4: Next investigation priority** | ⬜ Pending owner selection (aligned with D1) | Owner must select A, B, or C aligned with D1 |

**P2-A acceptance position**: 7 PASS + 27 UNVERIFIED = 34, **UNACCEPTED**.

**No further agent action will be taken** without explicit owner authorization on decisions D1–D4.

**No production-readiness or P2-A acceptance claim is authorised.**