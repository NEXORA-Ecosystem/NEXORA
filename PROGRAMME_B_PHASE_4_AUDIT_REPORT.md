# Programme B — Phase 4 Production-Readiness Audit Report

**Status:** AUDIT COMPLETE — PENDING OWNER REVIEW  
**Programme:** NEXORA Programme B  
**Phase:** 4 — Production-readiness audit and verification  
**Date:** 2026-12-03  
**Repository:** `C:\xampp\htdocs\nxl`  
**HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c` (unchanged)  
**Branch:** `main`

> This report is an audit and evidence package only. It does **not** declare Production Release 1.0 readiness, production readiness, Phase 3 owner acceptance, Phase 4 closure, or closure of the Phase 2 risk register. It does **not** implement remediation, add features, commit, stage, push, tag, branch, merge, reset, or otherwise mutate Git history.

---

## 1. Authorisation and entry criteria

| Entry criterion | Evidence | Audit disposition |
|---|---|---|
| Owner decision on `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md` | `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md:3,10,35-38,186,190-205` records `Accept with documented exceptions` by written instruction; owner name/signature/date remain blank. | **Recorded, but not formally executed by owner signature/date.** The checklist is not an agent-signed acceptance. |
| Separate written instruction authorising Phase 4 execution by explicit reference to `PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md` | Owner message in this session: “I formally authorise NEXORA Programme B Phase 4 to commence, strictly within the scope and requirements defined in `PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md`.” | **Satisfied for this audit session.** |
| Phase 3 evidence gaps closed by five-test target; malformed JSON body / `limit` boundaries accepted as exceptions or separately scoped | `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md:22-27,143-149,165-176`; `compiler/tests/phase_3_task_api_tests.rs:368-532`; `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md:126-142,356-530`. | **Satisfied as recorded.** Transaction rollback injection and invalid-ID handling are evidenced; malformed JSON body and `limit` boundary edge coverage remain noted exceptions/gaps, not Phase 4 implementation scope. |
| Phase 2 risk register remains open unless separately closed by authorised change | `PROGRAMME_B_PHASE_2_FORMAL_ACCEPTANCE_CHECKLIST.md:39,86`; `PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md:29,47`; `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md:156-165,196-198`; `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md:538-544`. | **Satisfied.** The five registered risks remain open. |

**Scope control:** This audit followed `PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md`. No implementation remediation or feature work was performed.

---

## 2. Audit baseline and integrity

### 2.1 Git / worktree state

Commands (read-only):

```text
git -c safe.directory=C:/xampp/htdocs/nxl rev-parse HEAD
git -c safe.directory=C:/xampp/htdocs/nxl branch --show-current
git -c safe.directory=C:/xampp/htdocs/nxl --no-pager diff --cached --stat
git -c safe.directory=C:/xampp/htdocs/nxl status --short
git -c safe.directory=C:/xampp/htdocs/nxl hash-object .github/workflows/ci.yml
git -c safe.directory=C:/xampp/htdocs/nxl rev-parse HEAD:.github/workflows/ci.yml
```

Observed:

```text
HEAD:            2203d916c4874e8bda020d1e089ee4cbc3a9493c
Branch:          main
Staged diff:     empty
Status lines:    51
ci.yml HEAD:     2aed6f938876095d5d0388a4bbce4a66707d98e2
ci.yml working:  2aed6f938876095d5d0388a4bbce4a66707d98e2
```

**Integrity finding:** no Git mutation was performed by this audit. The worktree was already dirty before and after the audit: 51 status lines including previously authorised uncommitted Phase 2/Phase 3 work, C1/C2 source changes, and untracked Clippy C0–C5 reports. This Phase 4 report is an additional untracked evidence artefact.

### 2.2 Environment and toolchain

```text
cargo 1.100.0 (3acc79c0c 2026-11-05)
rustc 1.100.0 (0ef1bc386 2026-11-09)
rustfmt 1.11.0-stable (0ef1bc3860 2026-11-09)
clippy 0.1.100 (0ef1bc3860 2026-11-09)
Host: Windows, MSVC environment initialised via vcvars64.bat
Workspace: C:\xampp\htdocs\nxl\compiler
```

**Caveat:** The current green quality-gate evidence is produced in this dirty worktree with MSVC toolchain. It is not evidence for committed HEAD alone; committed HEAD is the C0 baseline state where 294 Clippy findings were previously recorded.

---

## 3. Quality gates executed during Phase 4 audit

All commands run from `C:\xampp\htdocs\nxl\compiler` after `vcvars64.bat` with `stable-x86_64-pc-windows-msvc`.

| Gate | Command | Exit | Result | Log |
|---|---|---:|---|---|
| Formatting | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | Pass | `C:\Users\mirro\AppData\Local\Temp\opencode\p4_fmt.log` |
| Exact Clippy CI gate | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | 0 | **0 findings** (`COUNT= 0`) | `C:\Users\mirro\AppData\Local\Temp\opencode\p4_clippy.log` |
| Full workspace tests | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | 0 | **52 result blocks, 1,319 passed, 0 failed, 0 ignored, 0 filtered** | `C:\Users\mirro\AppData\Local\Temp\opencode\p4_full_workspace.log` |

Targeted conformance/API suites (all exit 0):

| Target | Passed | Failed | Log |
|---|---:|---:|---|
| `module_3_1_a5_tests` | 30 | 0 | `p4_test_module_3_1_a5_tests.log` |
| `module_3_1_a6_tests` | 17 | 0 | `p4_test_module_3_1_a6_tests.log` |
| `module_3_1_a7_tests` | 14 | 0 | `p4_test_module_3_1_a7_tests.log` |
| `language_frontend_tests` | 129 | 0 | `p4_test_language_frontend_tests.log` |
| `generics_tests` | 46 | 0 | `p4_test_generics_tests.log` |
| `ownership_tests` | 48 | 0 | `p4_test_ownership_tests.log` |
| `type_system_baseline_tests` | 35 | 0 | `p4_test_type_system_baseline_tests.log` |
| `module_3_1_a2_tests` | 15 | 0 | `p4_test_module_3_1_a2_tests.log` |
| `module_3_1_a3_tests` | 19 | 0 | `p4_test_module_3_1_a3_tests.log` |
| `module_3_1_a4_tests` | 28 | 0 | `p4_test_module_3_1_a4_tests.log` |
| `wasm_backend_tests` | 26 | 0 | `p4_test_wasm_backend_tests.log` |
| `p6_rust_tests` | 6 | 0 | `p4_test_p6_rust_tests.log` |
| `phase_2_handler_tests` | 19 | 0 | `p4_test_phase_2_handler_tests.log` |
| `phase_3_task_api_tests` | 5 | 0 | `p4_test_phase_3_task_api_tests.log` |

**Audit note:** The Clippy gate is green in the current audited worktree. This does **not** make CI green for committed HEAD. `PRODUCTION_READINESS.md` still records the 294-finding/exit-101 baseline at HEAD and must not be treated as green without committed remediation.

---

## 4. Work-package findings

## P4.1 — Compiler and language baseline

**Primary evidence:** `specifications/language-conformance.md`, `specifications/language-specification.md`, `specifications/nxl-grammar.ebnf`, `docs/04-language-reference.md`, `docs/26-diagnostics.md`, `IMPLEMENTATION_STATUS.md`, `compiler/tests/module_3_1_a5_tests.rs`, `module_3_1_a6_tests.rs`, `module_3_1_a7_tests.rs`, `language_frontend_tests.rs`, `.github/workflows/ci.yml`.

**Verified facts**
- The authoritative conformance matrix is `specifications/language-conformance.md` (status/declarations/statements/expressions/operators/types/modules+stdlib/backends/deferrals/deviations; `:1-220`).
- Conformance-lock and diagnostic suites pass in the audited worktree: A5 30/0, A6 17/0, A7 14/0. Selected targets for language/runtime parity also pass (see §3).
- Diagnostics contract is documented in `docs/26-diagnostics.md`; stability is enforced by inline assertions (`module_3_1_a6_tests.rs`, `compiler_tests.rs` CLI diagnostic tests), not snapshot files.
- Formatting gate passes; full workspace tests pass (52 blocks, 1,319 passed).

**Gaps / contradictions**
- **P4.1-G1 (High):** `language-conformance.md` is stale on maps/stdlib relative to current implementation and tests. Matrix still marks map literals/maps unsupported (`:105,147,182`) while `specifications/language-specification.md:705-732`, `docs/04-language-reference.md:227-273`, A5 (`a5_map_literals_are_now_lowered_but_sets_and_tuples_are_refused`) and type-system baseline show maps implemented.
- **P4.1-G2 (High):** Conformance matrix stdlib section omits implemented `std.collections`, `std.json`, `std.nuf`, `std.db` rows; only math/strings/crypto/http/networking/concurrency are listed.
- **P4.1-G3 (Medium):** Backend evidence citations in matrix point to `backend_wiring_tests` for JS/Rust; actual backend evidence is spread across `language_frontend_tests.rs`, `p6_rust_tests.rs`, A3/A4/A5/A6, `cabi_tests.rs`, `compiler_tests.rs`.
- **P4.1-G4 (Medium):** Matrix provenance is stale (`Evidence date 2026-11-11`, commit `cacef4e`) and predates Programme B P1–P3.
- **P4.1-G5 (Medium):** Matrix intro claims “documentation status” dimension but no table includes it.
- **P4.1-G6 (Medium):** `docs/04-language-reference.md` is internally inconsistent: lines around 103/369-372 still describe maps as limited/unavailable, contradicting its own implemented map/`std.collections` sections.
- **P4.1-G7 (High):** `IMPLEMENTATION_STATUS.md` is materially stale (2026-10-22-era counts and status claims) and should not be used as current evidence.
- **P4.1-G8 (Medium):** Diagnostic stability has no snapshot/golden corpus; A6 catalogue scan skips tooling `NXL1xxxx` codes and checks doc presence by substring, not exhaustive emitted-code parity.
- **P4.1-G9 (Medium):** Matrix rows are not structurally asserted by tests; drift can pass.

**Disposition:** Compiler/runtime gates pass in the audited dirty worktree. Documentation/conformance traceability is not production-grade because authoritative status documents are stale or contradictory.

## P4.2 — NUF/HTTP runtime

**Primary evidence:** `compiler/src/web.rs`, `compiler/src/handler.rs`, `compiler/src/devserver.rs`, `compiler/src/runtime.rs`, `compiler/src/openapi.rs`, `compiler/tests/module_3_1_a4_tests.rs`, `compiler/tests/phase_2_handler_tests.rs`, `docs/07-nuf.md`.

**Verified facts**
- Route methods are limited to GET/POST by route parser (`web.rs:202-214`); unsupported methods are rejected.
- Handler routes compile/load through `SiteContext`/`handler::load_and_validate_handler`; requests are executed through `handler::respond` and VM `execute_handler` (`web.rs:536-547,650-692`; `handler.rs:127-247`; `vm.rs:3818-3843`).
- Handler response contract is tested (`phase_2_handler_tests.rs`, 19/0 pass): JSON content type/headers, status mapping, body bytes, query params, invalid handler/runtime rejection, 413 body limit, 404/405 behavior as implemented.
- OpenAPI generation exists (`compiler/src/openapi.rs`) and is tested in module A4 (`module_3_1_a4_tests.rs` passes).

**Gaps / risks**
- **P4.2-G1 (Medium):** GET/POST-only routing is an explicit framework limitation; RESTful PUT/PATCH/DELETE are not natively supported (recorded as future enhancement, not delivered).
- **P4.2-G2 (High):** Handler execution has no timeout/cancellation/resource cap (`handler.rs:223-247`), reinforcing Phase 2 risk #4.
- **P4.2-G3 (Medium):** Handler program cache is unbounded (`web.rs:534-547`, `handler.rs:127-144`), reinforcing Phase 2 risk #3.
- **P4.2-G4 (Medium):** Handler path validation is lexical (`web.rs:278-298`); no symlink/canonicalization escape test evidence for handler loading, reinforcing Phase 2 risk #2.
- **P4.2-G5 (Low):** OpenAPI/runtime behavior is covered by tests but Phase 4 did not execute an independent HTTP conformance sweep beyond existing suites and Phase 3 API tests.

**Disposition:** NUF/HTTP behavior is evidenced for the implemented VM handler subset. Framework-level production hardening gaps remain open.

## P4.3 — NDB and migrations

**Primary evidence:** `compiler/src/ndb.rs`, `compiler/src/project.rs`, `docs/06-ndb.md`, `examples/task-management-api/database/migrations/0001_create_tasks.sql`, Phase 3 handler/tests.

**Verified facts**
- Migration lifecycle commands exist and are evidenced by Phase 3 example/tests: `db:create`, `db:migrate`, `db:status`, repeat `db:migrate` no-op, persistence across restart (`phase_3_task_api_tests.rs:310-366`, `examples/task-management-api/README.md:23-47`).
- Task API handlers use parameterised SQL (`?`, `CAST(? AS INTEGER)`) and explicit transactions for update/delete with rollback on missing row/failure (`handlers/create.nxl`, `list.nxl`, `get_one.nxl`, `update.nxl`, `delete.nxl`).
- Injected failure rollback is evidenced (`phase_3_task_api_tests.rs:368-460`).

**Gaps / risks**
- **P4.3-G1 (High):** Driver support claims are inconsistent. `docs/06-ndb.md:3` states four drivers supported; `docs/16-troubleshooting.md:7` states postgres not implemented / SQLite only live; `dist/PRODUCTION_READINESS.md:17` claims multi-driver. Phase 4 did not run multi-driver integration evidence.
- **P4.3-G2 (Medium):** NDB returns cell values as strings in observed API behavior (`examples/task-management-api/README.md:115-120`); consumers must account for type coercion. Not a defect by itself, but a contract/ergonomics constraint.
- **P4.3-G3 (Medium):** No documented application-data backup/restore procedure; `docs/21-deployment.md:149-160` covers schema rollback only and `RESTORE_NOTES.md` is not an operational restore guide.
- **P4.3-G4 (Medium):** DB error handling is narrowed in Phase 3 handlers (generic 500, no raw driver message), but framework-wide DB error safety remains an open Phase 2 risk.

**Disposition:** SQLite migration/transaction behavior is evidenced for the Task API example. Multi-driver production-readiness is not evidenced.

## P4.4 — Task Management API audit

**Primary evidence:** `examples/task-management-api/*`, `compiler/tests/phase_3_task_api_tests.rs`, `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`, `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md`.

**Verified facts**
- Five endpoints exist and match documented GET/POST adaptation (`nxl.toml:16-39`, `README.md:50-63`).
- CRUD, filtering, validation, structured errors, route/query params, JSON content type, persistence across restart, repeatable migration, injected-failure rollback, and invalid-ID handling are evidenced by code and by `phase_3_task_api_tests.rs` (5/0 pass).
- Update/delete are `POST` action endpoints because router accepts only GET/POST; this is explicitly documented and is a framework limitation, not hidden REST support.

**Gaps / risks**
- **P4.4-G1 (Medium):** Phase 3 acceptance is recorded as “Accept with documented exceptions” but owner name/signature/date are blank (`PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md:186,201-205`). Verification/readiness docs still describe acceptance as pending. This is an administrative traceability gap.
- **P4.4-G2 (Low):** Edge limits remain as recorded exceptions: malformed JSON body cases beyond covered paths and `limit` boundaries (`0`, negative, `101`) are not explicitly audited by dedicated transcript tests, though handler validation exists.
- **P4.4-G3 (Low):** Example demonstrates structured DB-error handling and rollback patterns, but does not close framework-wide DB error/path/cache/timeout/parity risks.

**Disposition:** Phase 3 Task API is functionally evidenced for its declared scope. Formal owner acceptance remains incomplete.

## P4.5 — Security risk register

The five registered Phase 2 risks remain **open**. No risk is closed by this audit.

| Risk | Status | Evidence | Audit notes |
|---|---|---|---|
| DB errors inside handlers | **Open (narrowed in example)** | `phase_2/3` reports/checklists keep open; Task API handlers return generic 500; `phase_3_task_api_tests.rs:368-460` proves injected update failure rolls back. | Narrowed for audited example handlers, not framework-wide. |
| Symlink-style handler path escape | **Open** | `web.rs:278-298` lexical route validation; handler load joins path (`handler.rs:127-141`, `web.rs:536-547`); no canonicalization/symlink escape test. | No dedicated escape proof. |
| Cache bounds/eviction | **Open** | `web.rs:534-547` unbounded `HashMap` cache; `handler.rs:127-144` no eviction. | No max-size/TTL/eviction control. |
| Handler timeout/cancellation | **Open** | `handler.rs:223-247` spawn_blocking await without timeout; `vm.rs:3818-3843` executes to completion/fault. | No request deadline/cancellation. |
| JS/Rust backend parity | **Open (by design/limitation)** | Handlers execute through VM only (`handler.rs:226-228`); JS/Rust backend capability limits in `backend.rs`; docs record VM-only. | No handler parity path or test. |

## P4.6 — CI and quality backlog

**Primary evidence:** `.github/workflows/ci.yml`, `scripts/ci.ps1`, `scripts/package-release.*`, Clippy C0–C5 reports, `PRODUCTION_READINESS.md`, Phase 4 gate logs.

**Verified facts**
- Exact CI clippy command in workflow is `cargo clippy --all-targets -- -D warnings` (`.github/workflows/ci.yml:26`), and it passes in the audited dirty worktree (exit 0, zero findings).
- C0 baseline recorded 294 findings at HEAD. C1–C5 reports document remediation and green local gates, but C5 owner acceptance is blank and the remediation is not committed.
- CI workflow file is unchanged from HEAD.

**Gaps / contradictions**
- **P4.6-G1 (Critical traceability):** Green Clippy evidence is not attached to a committed revision. A fresh checkout of HEAD would not contain the C1/C2 source fixes currently present only in the dirty worktree.
- **P4.6-G2 (High):** `PRODUCTION_READINESS.md` still reports 294 findings / exit 101 / CI red, conflicting with local C4/C5/Phase 4 evidence. Both statements are “true” for different tree states; the document must clearly distinguish committed HEAD from dirty worktree before any readiness decision.
- **P4.6-G3 (Medium):** `scripts/ci.ps1` is not CI-equivalent: it omits `-D warnings`, omits `--no-fail-fast`, and omits dependency audit/matrix behavior despite docs calling it equivalent.
- **P4.6-G4 (Medium):** `package-release.ps1` allows `-SkipTests`; default runs tests, but release claims in docs are stronger than unconditional script enforcement.

**Disposition:** The audited worktree is lint-clean; CI traceability is not release-grade because remediation is uncommitted and documentation is contradictory.

## P4.7 — CLI and operational repeatability

**Primary evidence:** `examples/task-management-api/README.md`, `docs/01-getting-started.md`, `docs/02-installation.md`, `docs/03-cli-reference.md`, `docs/06-ndb.md`, `docs/21-deployment.md`, `docs/platform-support.md`, `docs/onboarding-report.md`, installer scripts, `nxlc --help`.

**Verified facts**
- Task API operational path is documented for source checkout and installed `nxlc` (`examples/task-management-api/README.md:23-47`).
- SQLite migration lifecycle and serve flow are documented and evidenced.
- MSVC/Windows-specific toolchain constraints and serialized tests are recorded in prior verification/readiness docs.

**Gaps / risks**
- **P4.7-G1 (High):** Installer/docs command-name drift. Installers install only `nxlc` (`install/windows-x64/install.ps1`, `install/unix/install.sh`), while docs frequently instruct `nexora`/`nxl`; `docs/02-installation.md` claims both names on PATH. `nxlc` help banner shows `nxl <COMMAND>`.
- **P4.7-G2 (High):** Version stamp drift: crate/README/CHANGELOG 0.1.1, installer scripts and some packaged docs stamp 0.1.0.
- **P4.7-G3 (Medium):** Clean-machine installation evidence is missing/unverified (`docs/onboarding-report.md`, `docs/platform-support.md`).
- **P4.7-G4 (Medium):** Backup/restore for application data is undocumented; only schema rollback is documented. `RESTORE_NOTES.md` is not a restore procedure.
- **P4.7-G5 (Medium):** `nxlc.exe` in `compiler/target/debug` was not present as an evidence artifact in this audit; tests used `cargo run`/compiled test binaries. Repeatability for a packaged binary path needs explicit clean-run evidence.

**Disposition:** Operational path is documented for the Task API demo, but clean-machine/release-operational repeatability is not sufficiently evidenced.

## P4.8 — Documentation and release evidence

**Primary evidence:** `README.md`, `PRODUCTION_READINESS.md`, `CHANGELOG.md`, `RELEASE_NOTES.md`, `FINAL_RELEASE_REPORT.md`, `dist/*`, `docs/*`, Clippy/Phase 3 reports.

**Verified facts**
- `dist/NEXORA-0.1.1-windows-x64.zip` checksum matches `.sha256` (recorded by prior evidence pass; not re-packed/rebuilt).
- C0–C5 reports provide a traceable remediation narrative, but C5 owner acceptance is blank.

**Gaps / contradictions**
- **P4.8-G1 (High):** Stale/conflicting release docs in root/dist: `RELEASE_NOTES.md` / `FINAL_RELEASE_REPORT.md` describe 0.1.0/378 tests; `dist/PRODUCTION_READINESS.md` is an old P29 snapshot claiming clippy clean and NDB/NUF/NLS “YES”.
- **P4.8-G2 (High):** Phase 3 acceptance/documentation conflict: checklist has decision checked but unsigned; other docs say awaiting owner decision.
- **P4.8-G3 (High):** Phase 4 scope doc still says “NOT AUTHORISED/not started”; this audit was separately authorised by owner message but there is no committed authorisation record file update (and this audit does not mutate it).
- **P4.8-G4 (Medium):** Platform/runner and test-count claims in docs are stale relative to workflow and current 1,319-pass workspace evidence.
- **P4.8-G5 (Medium):** Documentation status labels diverge across `IMPLEMENTATION_STATUS.md`, conformance matrix, PRODUCTION_READINESS, and dist snapshots.

**Disposition:** Documentation is not sufficiently consistent for a production-readiness decision.

---

## 5. Risk register disposition (P4.5 required)

| Registered Phase 2 risk | Disposition | Owner decision required? |
|---|---|---|
| DB errors inside handlers | **Open — narrowed by example evidence, not closed** | Yes, before any closure claim |
| Symlink-style handler path escape | **Open — no canonicalization/escape proof** | Yes |
| Cache bounds/eviction | **Open — unbounded cache** | Yes |
| Handler timeout/cancellation | **Open — no timeout/cancellation** | Yes |
| JS/Rust backend parity | **Open — VM-only by design/limitation** | Yes |

No Phase 2 risk is closed by this report.

---

## 6. Production-readiness criteria traceability

| Criterion (P4 scope) | Evidence | Status | Notes |
|---|---|---|---|
| P4.1 Compiler/language baseline | fmt/clippy/tests pass; A5-A7/language/generics/ownership/type/wasm/p6 pass; conformance docs inspected | **Amber** | Gates pass in dirty worktree; conformance/status docs stale/inconsistent. |
| P4.2 NUF/HTTP runtime | web/handler/runtime/openapi source + Phase 2 handler tests + A4 tests | **Amber** | Core behavior evidenced; timeout/cache/path-escape hardening gaps open. |
| P4.3 NDB/migrations | ndB source/docs, migration SQL, Phase 3 handlers/tests, rollback injection | **Amber** | SQLite example evidenced; multi-driver claims inconsistent; backup/restore gap. |
| P4.4 Task Management API | example app, 5 integration tests, Phase 3 reports/checklist | **Amber** | Functional evidence strong; formal owner acceptance unsigned. |
| P4.5 Security risk register | Phase 2/3 risk docs, source review, tests | **Red** | All five risks remain open. |
| P4.6 CI/quality backlog | ci.yml, scripts, C0–C5 reports, P4 gate logs | **Amber** | Worktree lint-clean; committed traceability and doc consistency insufficient. |
| P4.7 CLI/operational repeatability | docs, installers, scripts, Task API README | **Red/Amber** | Major doc/installer/version/clean-machine gaps. |
| P4.8 Documentation/release evidence | README/PRODUCTION_READINESS/dist/docs/reports | **Red** | Material stale/conflicting release/readiness claims. |

**Overall audit recommendation:** **Not ready for a production-readiness declaration.** The audited dirty worktree shows strong green test/lint signals, but production-readiness is blocked by unresolved risk-register items, uncommitted remediation traceability, unsigned owner acceptance records, and major documentation/release-evidence inconsistencies.

---

## 7. Required owner decisions / follow-up actions (no implementation performed)

1. **Commit/traceability decision:** Decide whether and when to commit/stage the already-present C1/C2 remediation and C0–C5/Phase 4 evidence artefacts through an explicitly authorised Git action. Until committed, do not represent HEAD as Clippy-clean.
2. **Phase 3 formal acceptance:** Complete owner name/signature/date on `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md` (or record an explicit alternative decision). Current state is recorded but unsigned.
3. **Phase 2 risk register:** For each of the five open risks, issue an explicit disposition: accept risk, require remediation, or require further evidence. Do not close by implication.
4. **Documentation reconciliation:** Reconcile `PRODUCTION_READINESS.md`, `IMPLEMENTATION_STATUS.md`, `specifications/language-conformance.md`, `docs/04-language-reference.md`, dist snapshots, release notes, installer version stamps, and CI-script parity claims. This requires separate implementation/documentation authorisation.
5. **NDB driver claim decision:** Confirm supported driver scope. Either evidence postgres/mysql/mariadb or narrow documentation to SQLite/live-supported scope.
6. **Operational evidence:** Obtain clean-machine install/verify runs on supported platforms and document backup/restore expectations for application databases.
7. **Phase 4 next step:** If remediation is authorised, scope it as a separate written work package after owner review of this report. Do not treat this report as remediation authorisation.

---

## 8. Evidence index

- Phase 4 scope/authorisation: `PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md`, this session owner instruction.
- Phase 3 acceptance/checklist: `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md`, `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`.
- Phase 2 risk/acceptance: `PROGRAMME_B_PHASE_2_FORMAL_ACCEPTANCE_CHECKLIST.md`, `PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md`, `PROGRAMME_B_PHASE_2_VERIFICATION_REPORT.md`.
- Clippy remediation: `CLIPPY_REMEDIATION_C0_BASELINE_REPORT.md` through `CLIPPY_REMEDIATION_C5_FINAL_CLOSURE_REPORT.md`.
- Quality gate logs: `C:\Users\mirro\AppData\Local\Temp\opencode\p4_fmt.log`, `p4_clippy.log`, `p4_full_workspace.log`, `p4_test_*.log`.
- CI workflow: `.github/workflows/ci.yml` (unchanged from HEAD).

**Stop gate:** Phase 4 audit is complete and reported. No remediation or Phase 5/next-phase work has started. Await owner review and separate written instructions.