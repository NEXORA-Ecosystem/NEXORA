# PROGRAMME C2 P2-A C2 Owner Decision Request

**Repository**: `NEXORA-Ecosystem/NEXORA`  
**Branch**: `main`  
**HEAD**: `173555326f9909909f901908779eecfdb3698f40`  
**Report Date**: Fri Dec 25 2026  
**Status**: 🔍 Owner decision request — no implementation authorised  

## 1. Purpose

This request presents the owner with the outstanding decisions required to progress Programme C2 P2-A C2 investigation and potentially obtain genuine three-engine integration evidence.

**P2-A status**: UNACCEPTED (7 PASS + 27 UNVERIFIED = 34) — maintained from C1 and unchanged through C2 investigation.

---

## 2. Outstanding Owner Decisions

### Decision D1: MSVC Environment Issue Resolution

| Option | Description | Recommendation |
|---|---|---|
| **A: Authorize MSVC environment fix** | Install/configure `dlltool.exe` (Windows SDK); enable full `cargo test` execution; re-trigger workflow | **Recommended** — enables genuine three-engine evidence obtainment |
| **B: Proceed without environment fix** | Continue investigation with available data; classify root cause as INCONCLUSIVE; maintain P2-A UNACCEPTED | Acceptable if environment fix not possible |
| **C: Maintain status quo** | Document INCONCLUSIVE finding; no further agent action; P2-A remains UNACCEPTED | Passive; no progress |

**Rationale**: Option A is the most direct path to obtaining genuine three-engine integration evidence. The test target corrections (syntax + module wiring) are already published to `origin/main`; the blocking factor is the execution environment.

---

### Decision D2: Re-Trigger Workflow Timing

| Option | Description | Recommendation |
|---|---|---|
| **A: Re-trigger after Option A completion** | Resolve MSVC issue → re-trigger `.github/workflows/ndb-server-integration.yml` → capture full evidence | **Recommended** — only way to obtain genuine three-engine evidence |
| **B: Re-trigger without Option A** | Re-trigger workflow despite known environment limitation; expect INCONCLUSIVE result | Not recommended — would likely reproduce INCONCLUSIVE finding |
| **C: Do not re-trigger** | Maintain current status quo; P2-A remains UNACCEPTED; no further CI runs | Acceptable if owner prefers to maintain status quo |

**Rationale**: Option A is the only path that can produce genuine three-engine integration evidence, which is the prerequisite for P2-A acceptance per the owner's acceptance rule.

---

### Decision D3: P2-A Acceptance Claim

| Option | Description | Recommendation |
|---|---|---|
| **A: Claim P2-A acceptance** | Assert that P2-A is accepted based on contextual evidence; violate the acceptance rule | ❌ NOT RECOMMENDED — violates owner's explicit acceptance rule |
| **B: Maintain P2-A UNACCEPTED** | Document that P2-A remains UNACCEPTED until genuine three-engine evidence is obtained | **Recommended** — per the acceptance rule; consistent with all evidence |
| **C: Defer decision** | Hold P2-A status in abeyance; await future evidence or investigation | Acceptable as intermediate step |

**Rationale**: Per the acceptance rule documented in C1 and maintained through C2: "P2-A remains UNACCEPTED until PostgreSQL 16, MySQL 8 and MariaDB 11 each have independently demonstrated successful NEXORA connections, actual SQL execution and passing assertions." A green GitHub Actions run without this evidence is insufficient.

---

### Decision D4: Next Investigation Focus

| Option | Description | Recommendation |
|---|---|---|
| **A: MSVC environment fix** | Install `dlltool.exe`; re-run `cargo test --test ndb_server_integration_tests -- --nocapture`; capture diagnostics | **Recommended** — most direct path to evidence |
| **B: Alternative diagnostic approach** | Analyze available step summaries in detail; identify precise failure point from available data | Acceptable if MSVC fix not possible |
| **C: Different remediation** | Abort C2 investigation; document findings; maintain P2-A UNACCEPTED; consider C3 or different programme | Acceptable if owner prefers different focus |

**Rationale**: Option A is the most direct path to obtaining genuine three-engine integration evidence, which is the prerequisite for P2-A acceptance.

---

## 3. Evidence Summary — Informed Decision Context

| Evidence Type | Status | Detail |
|---|---|---|
| **Nine CI runs reconciled** | ✅ Complete | 5 dedicated Ubuntu workflow + 4 general CI |
| **Two blockages resolved** | ✅ Confirmed | `E0382` ownership error; `unclosed delimiter`/module wiring |
| **Latest failure INCONCLUSIVE** | ✅ Confirmed | Most probable cause: MSVC `dlltool.exe` environment issue |
| **P2-A acceptance** | ✅ Maintained | UNACCEPTED (7 PASS + 27 UNVERIFIED = 34) |
| **Three-engine evidence** | ❌ NOT OBTAINED | 0/9 runs produced genuine integration evidence |
| **Log accessibility** | ❌ LIMITED | GitHub API returns 403/404; diagnostics not extractable |

---

## 4. Recommended Owner Decision

| Decision | Recommendation |
|---|---|
| **D1: MSVC environment fix** | **Authorize Option A** — Install `dlltool.exe`; re-run cargo test; capture diagnostics; re-trigger workflow |
| **D2: Re-trigger workflow** | **Authorize Option A** — Only after MSVC fix; captures genuine evidence |
| **D3: P2-A acceptance** | **Maintain UNACCEPTED** — per acceptance rule; only new evidence changes status |
| **D4: Next investigation focus** | **Authorize Option A** — MSVC environment fix is the most direct path to evidence |

---

## 5. Final Disposition

### What Has Been Completed
- ✅ Nine CI runs reconciled across commits `6386884` → `4c804de` → `1735553`
- ✅ Two blockages resolved (`E0382`, `unclosed delimiter`)
- ✅ Test target corrections published to `origin/main`
- ✅ 28 C1 reports + 6 C2 reports produced
- ✅ P2-A status documented as UNACCEPTED (7 PASS + 27 UNVERIFIED = 34)
- ✅ All restrictions satisfied (no source/test/workflow/dependency modifications)
- ✅ No P2-B–P2-E, WS-01, or LC-024 work initiated
- ✅ No production-readiness or P2-A acceptance claims authorized

### What Requires Owner Decision
| Decision | Required Action | Status |
|---|---|---|
| **D1: MSVC environment fix** | Authorize environment modification | ⬜ Not yet decided |
| **D2: Re-trigger workflow** | Authorize workflow re-trigger after fix | ⬜ Not yet decided |
| **D3: P2-A acceptance** | Maintain UNACCEPTED (per rule) | ⬜ Already maintained |
| **D4: Next investigation focus** | Authorize MSVC fix as focus | ⬜ Not yet decided |

### Final Disposition
**P2-A: UNACCEPTED** — 7 PASS + 27 UNVERIFIED = 34. No change.

**Owner decisions required**:
1. **D1**: Authorize MSVC environment fix → enables evidence obtainment
2. **D2**: Authorize workflow re-trigger → after D1 completion
3. **D3**: Maintain UNACCEPTED (per acceptance rule) — no change needed
4. **D4**: Authorize MSVC fix as investigation focus

**No further agent action will be taken** without explicit owner authorization on these decisions.

---
**Stop**: Owner decision request complete. Decisions D1–D4 required before progression.

---
**No production-readiness or P2-A acceptance claim is authorised.**