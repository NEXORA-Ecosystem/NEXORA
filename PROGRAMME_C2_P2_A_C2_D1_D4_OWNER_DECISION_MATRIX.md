# PROGRAMME C2 P2-A C2 — D1–D4 Owner Decision Matrix

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 📋 Decision matrix — P2-A remains UNACCEPTED  

## 1. Purpose

This decision matrix evaluates the four owner decisions (D1–D4) as defined in the `PROGRAMME_C2_P2_A_C2_OWNER_DECISION_REQUEST.md`, preserving the exact original wording and available choices. The matrix provides technical consequences, risks, benefits, and recommendations for each decision without converting recommendations into owner approvals.

**P2-A acceptance position**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34 criteria); maintained throughout.

## 2. Decision Matrix — D1–D4

### D1 — MSVC Environment Issue Resolution

| Item | Content |
|---|---|
| **Decision identifier** | D1 |
| **Original decision question** | "MSVC Environment Issue Resolution — Options: A: Authorize MSVC environment fix; B: Proceed without environment fix; C: Maintain status quo" |
| **Available choices** | A: Authorize MSVC environment fix<br>B: Proceed without environment fix<br>C: Maintain status quo |
| **Technical consequences** | **A**: Enables full `cargo test` execution; resolves the likely root cause (MSVC `dlltool.exe` environment issue); makes evidence obtainment possible<br>**B**: Maintains INCONCLUSIVE classification; no new evidence possible; preserves current INCONCLUSIVE finding<br>**C**: Same as B; explicit maintenance of INCONCLUSIVE classification; no progress |
| **Risks** | **A**: ⚠️ Requires Windows SDK toolchain installation; environment modification risk; potential for unexpected compilation behavior<br>**B**: ❌ Perpetuates inability to obtain genuine three-engine evidence; P2-A remains UNACCEPTED<br>**C**: ⚠️ No progress; P2-A remains UNACCEPTED indefinitely |
| **Benefits** | **A**: ✅ Enables genuine three-engine evidence obtainment; ✅ Most direct path to potential P2-A acceptance<br>**B**: ⚠️ Status quo maintained; no new evidence<br>**C**: ⚠️ No progress; maintains current state |
| **Recommended choice** | **A: Authorize MSVC environment fix** | This is the most direct path to obtaining genuine three-engine integration evidence. The test target corrections are already published to `origin/main`; the blocking factor is the execution environment. |
| **Dependencies** | Owner authorization for Windows SDK installation; PATH configuration for `dlltool.exe` and related tools; verification that `cargo test --test ndb_server_integration_tests --no-run` passes | 
| **Approval boundaries** | **Gate 1**: Owner authorization for MSVC environment modification — if denied, maintain INCONCLUSIVE classification; P2-A remains UNACCEPTED; no further agent action |
| **Actions requiring separate approval** | — Windows SDK installation<br>— `dlltool.exe` PATH configuration<br>— Verification cargo test command<br>— Workflow re-trigger (requires Gate 1 + Gate 2) |

### D2 — CI Workflow Re-trigger Timing

| Item | Content |
|---|---|
| **Decision identifier** | D2 |
| **Original decision question** | "Re-Trigger Workflow Timing — Options: A: Re-trigger after Option A completion; B: Re-trigger without Option A; C: Do not re-trigger" |
| **Available choices** | A: Re-trigger after Option A completion<br>B: Re-trigger without Option A<br>C: Do not re-trigger |
| **Technical consequences** | **A**: ✅ Only path to obtain genuine three-engine integration evidence; captures full diagnostics after MSVC fix; potential P2-A acceptance if evidence obtained<br>**B**: ❌ Will likely reproduce INCONCLUSIVE finding; no new evidence; wastes CI run credit; confirms existing classification<br>**C**: ⚠️ Maintains current status; no new runs; P2-A remains UNACCEPTED; avoids wasting run credit |
| **Risks** | **A**: ⚠️ Depends on Option A completion; workflow may again fail; if fails, must classify as INCONCLUSIVE and decide on further action<br>**B**: ❌ Wastes CI run credit; no new information; confirms INCONCLUSIVE finding<br>**C**: ⚠️ No progress; maintains status quo; avoids wasted runs but delays evidence obtainment |
| **Benefits** | **A**: ✅ Enables evidence obtainment; ✅ Potential P2-A acceptance if all 3 engines PASS<br>**B**: ⚠️ Confirms existing INCONCLUSIVE classification<br>**C**: ✅ Avoids wasted CI run credit; maintains status quo |
| **Recommended choice** | **A: Re-trigger after Option A completion** | This is the only path that can produce genuine three-engine integration evidence, which is the prerequisite for P2-A acceptance per the owner's acceptance rule. |
| **Dependencies** | Completion of D1 (MSVC environment fix); access to GitHub Actions workflow re-trigger; capability to capture full job logs and `eprintln!` output |
| **Approval boundaries** | **Gate 2**: Owner authorization for workflow re-trigger — if denied, maintain current status; P2-A remains UNACCEPTED; no CI re-trigger |
| **Actions requiring separate approval** | — GitHub Actions workflow re-trigger<br>— Log capture and diagnostic collection<br>— Engine evidence classification (PASS/PARTIAL/NOT VERIFIED per engine) |

### D3 — P2-A Acceptance Claim

| Item | Content |
|---|---|
| **Decision identifier** | D3 |
| **Original decision question** | "P2-A Acceptance Claim — Options: A: Claim acceptance (violates rule); B: Maintain UNACCEPTED (per rule); C: Defer decision" |
| **Available choices** | A: Claim acceptance (violates rule)<br>B: Maintain UNACCEPTED (per rule)<br>C: Defer decision |
| **Technical consequences** | **A**: ❌ Violates explicit acceptance rule: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions."<br>❌ Inappropriate claim; would be misleading; breaks owner trust<br>**B**: ✅ Per the acceptance rule documented in C1 and maintained through C2:<br>> "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions."<br>> A green GitHub Actions run without this evidence is insufficient.<br>> Only new, independently verifiable evidence may change this status.<br>✅ Consistent with all evidence; ✅ Honest; ✅ Maintains current classification<br>**C**: ⚠️ Holds P2-A status in abeyance; no immediate change; ✅ Keeps options open; ⚠️ Delays decision; acceptable as intermediate step |
| **Risks** | **A**: ❌ Breaks owner trust; ❌ Inappropriate claim without new evidence; ❌ Violates the foundational acceptance rule of the programme<br>**B**: ❌ P2-A remains UNACCEPTED (but this is the correct per the rule); ❌ No change in status<br>**C**: ⚠️ Delays final decision; ✅ Keeps options open; ⚠️ May create uncertainty about programme status |
| **Benefits** | **A**: ❌ Not recommended under any circumstances; would constitute an unauthorized acceptance claim<br>**B**: ✅ Consistent with all available evidence; ✅ Honest classification; ✅ Maintains programme integrity<br>**C**: ✅ Keeps options open for future evidence; ✅ No immediate wrong action |
| **Recommended choice** | **B: Maintain UNACCEPTED (per rule)** | Per the explicit acceptance rule: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions." A green GitHub Actions run without this evidence is insufficient. Only new, independently verifiable evidence may change this status. |
| **Dependencies** | — No dependencies; this decision is self-contained based on the acceptance rule |
| **Approval boundaries** | **Gate 3**: If 3 engines PASS (after evidence obtainment via D1+D2): authorize acceptance criteria update (27 UNVERIFIED → PASS). If not: maintain UNACCEPTED. |
| **Actions requiring separate approval** | — Acceptance criteria update (only if all 3 engines produce genuine PASS evidence)<br>— Production-readiness or release-certification claims (strictly prohibited without evidence) |

### D4 — Next Investigation Focus

| Item | Content |
|---|---|
| **Decision identifier** | D4 |
| **Original decision question** | "Next Investigation Focus — Options: A: MSVC environment fix; B: Alternative diagnostic approach; C: Different remediation" |
| **Available choices** | A: MSVC environment fix<br>B: Alternative diagnostic approach<br>C: Different remediation (abort C2; document findings; maintain P2-A UNACCEPTED; consider C3 or different programme) |
| **Technical consequences** | **A**: ✅ Most direct path to obtaining genuine three-engine integration evidence; enables D2 re-trigger and has the highest probability of producing evidence<br>⚠️ Requires Windows SDK; environment modification<br>**B**: ⚠️ Limited by inaccessible logs (GitHub API 403/404); may identify failure point without environment fix; may yield partial information but not full evidence<br>**C**: ⚠️ Abandons current investigation path; ✅ No new risk; ✅ Documents findings; maintains P2-A UNACCEPTED; ⚠️ Wastes prior investigation effort (6 C2 reports produced) |
| **Risks** | **A**: ⚠️ Windows SDK installation risk; but this is manageable; the risk of NOT resolving (perpetuating INCONCLUSIVE and P2-A UNACCEPTED) is greater<br>**B**: ⚠️ May yield partial information; unlikely to produce full three-engine evidence without environment fix<br>**C**: ⚠️ Wastes 6 C2 reports of investigation effort; no new evidence; maintains status quo |
| **Benefits** | **A**: ✅ Most efficient path to evidence obtainment; ✅ Enables D2 re-trigger; ✅ Highest probability of producing genuine three-engine evidence<br>**B**: ⚠️ May yield some diagnostic information; limited gain given inaccessible logs<br>**C**: ✅ No additional risk; ✅ Maintains current classification; ✅ Abandons path if owner prefers different focus |
| **Recommended choice** | **A: MSVC environment fix** | This is the most efficient path to obtaining genuine three-engine integration evidence. It enables D2 re-trigger and has the highest probability of producing evidence that could change P2-A acceptance. |
| **Dependencies** | Owner authorization for D1 (MSVC environment fix); access to Windows toolchain; verification that `cargo test --test ndb_server_integration_tests --no-run` passes after fix |
| **Approval boundaries** | **Gate 4**: If D1 authorized and environment fix implemented: proceed to D2 (workflow re-trigger). If D1 denied: maintain INCONCLUSIVE classification; P2-A UNACCEPTED; no further agent action. |
| **Actions requiring separate approval** | — MSVC environment fix (Windows SDK installation)<br>— Post-fix verification cargo test command<br>— Workflow re-trigger (D2 Gate 2)<br>— Engine evidence classification (PASS/PARTIAL/NOT VERIFIED per engine) |

## 3. Decision Consistency Analysis

All four decisions form a coherent pathway:

| Decision | Choice | Forms Consistent Pathway With |
|---|---|---|
| **D1** | A (MSVC environment fix) | Enables D2; enables evidence; enables potential P2-A acceptance |
| **D2** | A (re-trigger after Option A) | Requires D1; produces evidence; enables D3 determination |
| **D3** | B (maintain UNACCEPTED per rule) | Maintains integrity; only changes with new evidence from D1+D2 |
| **D4** | A (MSVC environment fix) | Consistent with D1; most direct path; recommended across both decisions |

**No contradictions** exist among the four decisions when the recommended options are selected.

## 4. Evidence Supporting Recommendations

| Decision | Key Evidence | Recommendation Basis |
|---|---|---|
| **D1** | - STRONGLY INFERRED root cause: MSVC `dlltool.exe` environment issue<br>- Steps 1–5 of all 9 CI runs succeeded (including `rustup target add x86_64-pc-windows-gnu`)<br>- Without `dlltool.exe`, full test binary execution and linking cannot be guaranteed<br>- Test target corrections already published to `origin/main`; only execution environment blocks further progress | Most direct path to evidence obtainment |
| **D2** | - Only path that can produce genuine three-engine integration evidence<br>- After MSVC fix, re-trigger would capture full diagnostics<br>- Would enable classification of each engine as PASS, PARTIAL, or NOT VERIFIED<br>- If all 3 engines PASS: P2-A acceptance criteria updated (27 UNVERIFIED → PASS) | Only path to evidence obtainment |
| **D3** | - Per the acceptance rule: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions."<br>- A green GitHub Actions run without this evidence is insufficient<br>- Only new, independently verifiable evidence may change this status<br>- All 9 CI runs produced 0 engines with genuine integration evidence | Maintain UNACCEPTED per explicit rule |
| **D4** | - Most direct path to evidence obtainment<br>- Enables D2 re-trigger<br>- Highest probability of producing genuine three-engine evidence<br>- Alternative (B) has limited information gain given inaccessible GitHub API logs | Most efficient path; recommended across both D1 and D4 |

## 5. Stop Condition

**Decision matrix complete.** All four D1–D4 decisions analyzed with original wording preserved, recommendations provided, and explicit owner approval boundaries defined.

**P2-A acceptance position**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34 criteria); maintained throughout.

**No further agent action will be taken** without explicit owner authorization on decisions D1–D4.

**No production-readiness or P2-A acceptance claim is authorised.**