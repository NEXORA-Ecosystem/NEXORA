# Programme B Phase 4R — Baseline Preservation and Decision Register

**Status:** P4R.0 COMPLETE — PENDING OWNER REVIEW  
**Programme:** NEXORA Programme B Phase 4R  
**Work package:** P4R.0 — Baseline preservation and decision register  
**Date:** 2026-12-03  
**Repository:** `C:\xampp\htdocs\nxl`  
**GitHub:** `https://github.com/NEXORA-Ecosystem/NEXORA`  
**Expected HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c`  
**Actual HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c` (verified unchanged)  
**Branch:** `main`  
**Authoritative audit:** `PROGRAMME_B_PHASE_4_AUDIT_REPORT.md`  
**Stop gate:** No implementation is authorised by this report. P4R.1 and all later packages remain blocked pending explicit owner approval.

> P4R.0 is an evidence-only baseline package. No source, test, CI, documentation or existing project file was modified. No Git mutation was performed. Only this new report and temporary logs outside the repository were created.

---

## 1. Repository integrity baseline

### 1.1 Location and Git state

| Item | Value |
|---|---|
| Repository path | `C:\xampp\htdocs\nxl` |
| GitHub | `https://github.com/NEXORA-Ecosystem/NEXORA` |
| HEAD | `2203d916c4874e8bda020d1e089ee4cbc3a9493c` |
| Branch | `main` |
| Staged diff | Empty |
| Short status (`git status --short`) | 52 lines at baseline capture |
| Full status (`--untracked-files=all`) | 60 entries |
| Modified tracked files | 32 |
| Staged changes | 0 |
| Untracked entries | 28 (`--untracked-files=all`) |
| Deleted files | 0 |
| Working-tree diff | 151,615 bytes |
| Git mutations | None |

The Phase 4 audit recorded 51 short status lines. The reproduced baseline is 52 short lines because `PROGRAMME_B_PHASE_4_AUDIT_REPORT.md` is now present as an additional untracked artefact. The 60-entry full status expands untracked directories into individual files; it is not a contradiction.

### 1.2 Baseline commands

All Git commands were read-only:

```text
git -c safe.directory=C:/xampp/htdocs/nxl rev-parse HEAD
git -c safe.directory=C:/xampp/htdocs/nxl branch --show-current
git -c safe.directory=C:/xampp/htdocs/nxl status --porcelain=v1 --untracked-files=all
git -c safe.directory=C:/xampp/htdocs/nxl status --short
git -c safe.directory=C:/xampp/htdocs/nxl --no-pager diff --no-ext-diff
git -c safe.directory=C:/xampp/htdocs/nxl --no-pager diff --cached --no-ext-diff
git -c safe.directory=C:/xampp/htdocs/nxl --no-pager diff --stat
git -c safe.directory=C:/xampp/htdocs/nxl --no-pager diff --name-only
git -c safe.directory=C:/xampp/htdocs/nxl ls-files --others --exclude-standard
```

### 1.3 Baseline evidence artefacts

All retained outside the repository in `C:\Users\mirro\AppData\Local\Temp\opencode\`:

| Artefact | Purpose | SHA-256 |
|---|---|---|
| `p4r0_status.txt` | Full status, untracked files expanded | `d74612c432dbe2eab6fafc509d8f59b848d0da4fac68c3564608dd5d4dc47764` |
| `p4r0_status_short.txt` | Short status | `18262968b91c5615b08569e80ac52e951e0ad420a207a85a0bf42b4f5acaf0e3` |
| `p4r0_working_tree.diff` | Complete unstaged working-tree diff | `3abff76ca5242ad8aae0e75e4d9286c3ddf400d335c8b12626cb792440dc549b` |
| `p4r0_staged.diff` | Empty staged diff | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `p4r0_diff_stat.txt` | Diff summary | `a94c1d64566cc76bd7736c80ef681104d3e969d86c312aa1e8b8d5f7738f367e` |
| `p4r0_modified_files.txt` | Modified tracked file list | `098aa2d73cc7d2e4fcc0a646abf1a91d9852389c4caecdd96d48d5eda5e51880` |
| `p4r0_untracked_files.txt` | Untracked file list | `96efc6c46df983701daf3eed50727248776116f29474e713f5c192a11b246389` |
| `p4r0_file_baseline.json` | SHA-256 manifest of 480 repository files | `fc937934f3abd2412121d46884ce4231dd5658bbf69a8cce5a0d82dd65b1c188` |

File-level baseline scope: all regular files excluding `.git`, `compiler/target`, `apps/android/build`, `node_modules` and `.vs`. Generated build directories were excluded because they are not source evidence.

### 1.4 Rust source integrity

SHA-256 hashes of all 85 `compiler/src/**/*.rs` and `compiler/tests/**/*.rs` files were compared with the C3, C4 and Phase 4 manifests:

```text
Current Rust files compared: 85
Changed vs c3_pre_hashes.json: 0
Changed vs c4_pre_hashes.json: 0
Changed vs p4_post_hashes.json: 0
```

This confirms no Rust source or test file changed during P4R.0.

---

## 2. Existing uncommitted work preserved

### 2.1 Tracked modified files

The 32 modified tracked files are:

```text
PRODUCTION_READINESS.md
compiler/src/backend.rs
compiler/src/cli.rs
compiler/src/concurrency.rs
compiler/src/debugger.rs
compiler/src/dev.rs
compiler/src/devserver.rs
compiler/src/diagnostic.rs
compiler/src/handler.rs
compiler/src/hir.rs
compiler/src/lexer.rs
compiler/src/lib.rs
compiler/src/mobile.rs
compiler/src/nir.rs
compiler/src/parser.rs
compiler/src/pkg.rs
compiler/src/project.rs
compiler/src/runtime.rs
compiler/src/stdlib.rs
compiler/src/vm.rs
compiler/src/wasm_backend.rs
compiler/src/web.rs
compiler/tests/compiler_tests.rs
compiler/tests/language_frontend_tests.rs
compiler/tests/module_3_0_gate2_tests.rs
compiler/tests/module_3_1_a4_tests.rs
compiler/tests/module_3_1_a5_tests.rs
compiler/tests/module_3_1_a6_tests.rs
compiler/tests/module_3_1_a7_tests.rs
compiler/tests/nir_validation_tests.rs
compiler/tests/phase_2_handler_tests.rs
examples/README.md
```

### 2.2 Untracked files

The 28 untracked entries are:

```text
CLIPPY_REMEDIATION_C0_BASELINE_REPORT.md
CLIPPY_REMEDIATION_C1_LARGE_ERROR_REPORT.md
CLIPPY_REMEDIATION_C2_REMAINING_LINT_REPORT.md
CLIPPY_REMEDIATION_C3_REGRESSION_VERIFICATION_REPORT.md
CLIPPY_REMEDIATION_C4_CI_GATE_RESTORATION_REPORT.md
CLIPPY_REMEDIATION_C5_FINAL_CLOSURE_REPORT.md
PROGRAMME_B_PHASE_2_CLIPPY_BASELINE_COMPARISON_REPORT.md
PROGRAMME_B_PHASE_2_CLOSEOUT_REPORT.md
PROGRAMME_B_PHASE_2_FORMAL_ACCEPTANCE_CHECKLIST.md
PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md
PROGRAMME_B_PHASE_2_QUALITY_REMEDIATION_REPORT.md
PROGRAMME_B_PHASE_2_VERIFICATION_REPORT.md
PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md
PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md
PROGRAMME_B_PHASE_3_IMPLEMENTATION_REPORT.md
PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md
PROGRAMME_B_PHASE_4_AUDIT_REPORT.md
PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md
compiler/tests/phase_3_task_api_tests.rs
examples/task-management-api/README.md
examples/task-management-api/database/migrations/0001_create_tasks.sql
examples/task-management-api/handlers/create.nxl
examples/task-management-api/handlers/delete.nxl
examples/task-management-api/handlers/get_one.nxl
examples/task-management-api/handlers/list.nxl
examples/task-management-api/handlers/update.nxl
examples/task-management-api/nxl.toml
examples/task-management-api/src/main.nxl
```

The Phase 4 audit report SHA-256 is `190a917cdb3d96ce934c0494433e89d166030016416f04ca965b10467b359350`.

### 2.3 Clippy C1–C5 changes identified

| Package | Identified change class | Evidence |
|---|---|---|
| C0 | Evidence only | Untracked `CLIPPY_REMEDIATION_C0_BASELINE_REPORT.md`; 294-finding baseline. |
| C1 | Public error API changes | Working-tree diff contains `DiagnosticResult<T>`, `CliResult<T> = Result<T, Box<CliError>>`, `json_diagnostics(&[Box<CliError>])`, boxed `Diagnostic`/`CliError`/`VmFailure` payloads and builder returns of `Box<Self>`. |
| C2 | Remaining lint fixes | Working-tree diff contains private helper types `TypeResolutionEnv`, `EnumVariantTarget` and `LoadState`; report records 16 library lints plus six latent test-target lints resolved. |
| C3 | Evidence only | Untracked C3 report; no source/test mutation. |
| C4 | Evidence only | Untracked C4 report; CI workflow unchanged. |
| C5 | Evidence only | Untracked C5 closure report; owner acceptance fields blank. |

C5 report SHA-256: `25d2ee3581f3af469cc6ab4e03addd59cba42ad1d05a2106515f8d7b25f9d092`.

### 2.4 Phase 2 and Phase 3 changes identified

Phase 2 evidence and accepted-exception artefacts are present as untracked reports/checklists. Phase 3 implementation is present as untracked `examples/task-management-api/**` and `compiler/tests/phase_3_task_api_tests.rs`. Related tracked modifications include `PRODUCTION_READINESS.md`, `examples/README.md`, and test files used for diagnostic/API evidence completion.

The Phase 3 formal acceptance checklist has the decision `Accept with documented exceptions` recorded, but owner name, signature and date fields remain blank. Its SHA-256 is `0b19e179cd3dd827cf3bb44a4cef9d9a1e873d2118dee78582be095902a431f5`.

---

## 3. Verification evidence

### 3.1 Toolchain

```text
cargo 1.100.0 (3acc79c0c 2026-11-05)
rustc 1.100.0 (0ef1bc386 2026-11-09)
rustfmt 1.11.0-stable (0ef1bc3860 2026-11-09)
clippy 0.1.100 (0ef1bc3860 2026-11-09)
Host: Windows, MSVC environment initialised via vcvars64.bat
```

### 3.2 Commands and exits

All commands run from `C:\xampp\htdocs\nxl\compiler` with `stable-x86_64-pc-windows-msvc`.

| Gate | Command | Exit | Result | Log SHA-256 |
|---|---|---:|---|---|
| Formatting | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | Pass | `6dc197d4bb8f6a0a87d76908713556b273d53b6979dbf0181c39d76396609dcd` |
| Exact Clippy CI gate | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | 0 | 0 findings (`COUNT= 0`) | `7b5f5e82ea13a11f513792bd652940d2e6ae708c7f504a9fc388d8bb8b2e19a7` |
| Full workspace tests | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | 0 | 52 result blocks, 1,319 passed, 0 failed, 0 ignored, 0 filtered | `c391528d004cf45bc30fb7ee4bc7acd8fd885e86e1b5643928b98fa4682961ef` |

Phase 4 targeted results remain valid for this baseline because Rust source/test hashes are unchanged:

| Target | Result |
|---|---:|
| `module_3_1_a5_tests` | 30 passed / 0 failed |
| `module_3_1_a6_tests` | 17 passed / 0 failed |
| `module_3_1_a7_tests` | 14 passed / 0 failed |
| `language_frontend_tests` | 129 passed / 0 failed |
| `generics_tests` | 46 passed / 0 failed |
| `ownership_tests` | 48 passed / 0 failed |
| `type_system_baseline_tests` | 35 passed / 0 failed |
| `module_3_1_a2_tests` | 15 passed / 0 failed |
| `module_3_1_a3_tests` | 19 passed / 0 failed |
| `module_3_1_a4_tests` | 28 passed / 0 failed |
| `wasm_backend_tests` | 26 passed / 0 failed |
| `p6_rust_tests` | 6 passed / 0 failed |
| `phase_2_handler_tests` | 19 passed / 0 failed |
| `phase_3_task_api_tests` | 5 passed / 0 failed |

### 3.3 Critical interpretation

The green formatting, Clippy and test results apply to the **current uncommitted working tree**. They do **not** prove that committed HEAD contains the C1/C2 source fixes. `PRODUCTION_READINESS.md` still records the historical 294-finding/exit-101 baseline for HEAD. This distinction must be preserved in every subsequent package.

---

## 4. Complete audit finding inventory and classification

Classification keys:

- **I** — implementation defect or missing control.
- **L** — documented framework limitation.
- **D** — documentation/status inconsistency.
- **E** — missing evidence or traceability.
- **R** — registered risk requiring owner disposition before closure.

| ID | Finding | Primary class | Open? | Target package |
|---|---|---|---|---|
| P4.1-G1 | Conformance matrix stale on maps/stdlib versus implementation/tests | D | Yes | P4R.5 |
| P4.1-G2 | Conformance matrix omits implemented stdlib entries | D | Yes | P4R.5 |
| P4.1-G3 | Backend evidence references point to wrong test target | D/E | Yes | P4R.5 |
| P4.1-G4 | Conformance evidence provenance stale | D/E | Yes | P4R.5 |
| P4.1-G5 | Matrix promises documentation-status dimension but lacks it | D | Yes | P4R.5 |
| P4.1-G6 | `docs/04-language-reference.md` contradicts itself on maps | D | Yes | P4R.5 |
| P4.1-G7 | `IMPLEMENTATION_STATUS.md` materially stale | D | Yes | P4R.5 |
| P4.1-G8 | Diagnostic stability lacks snapshots/golden corpus; catalogue scan partial | E | Yes | P4R.5 |
| P4.1-G9 | Matrix rows not structurally asserted; drift can pass | E | Yes | P4R.5 |
| P4.2-G1 | GET/POST-only routing; no native PUT/PATCH/DELETE | L | Yes | P4R.2 |
| P4.2-G2 | Handler execution has no timeout/cancellation/resource cap | I/R | Yes | P4R.1, P4R.2 |
| P4.2-G3 | Handler program cache unbounded | I/R | Yes | P4R.1, P4R.2 |
| P4.2-G4 | Handler path validation lexical; no canonicalization proof | I/R | Yes | P4R.1, P4R.2 |
| P4.2-G5 | No independent Phase 4 HTTP conformance sweep beyond existing suites | E | Yes | P4R.2, P4R.4 |
| P4.3-G1 | NDB driver-support claims inconsistent | D | Yes | P4R.3 |
| P4.3-G2 | NDB cell values returned as strings | L/D | Yes | P4R.3 |
| P4.3-G3 | No application-data backup/restore procedure | I/E/D | Yes | P4R.3 |
| P4.3-G4 | Framework-wide DB error safety open; example narrows only | I/R | Yes | P4R.1, P4R.3 |
| P4.4-G1 | Phase 3 acceptance recorded but unsigned | E/D | Yes | P4R.4 |
| P4.4-G2 | Malformed JSON and `limit` boundary evidence gaps | E | Yes | P4R.4 |
| P4.4-G3 | Task API example does not close framework-wide risks | E/R | Yes | P4R.1, P4R.4 |
| P4.5-R1 | DB errors inside handlers | R | Yes | P4R.1 |
| P4.5-R2 | Symlink-style handler path escape | R | Yes | P4R.1 |
| P4.5-R3 | Cache bounds/eviction | R | Yes | P4R.1 |
| P4.5-R4 | Handler timeout/cancellation | R | Yes | P4R.1 |
| P4.5-R5 | JS/Rust backend parity | R | Yes | P4R.1 |
| P4.6-G1 | Green Clippy result not tied to committed revision | E | Yes | P4R.6 |
| P4.6-G2 | `PRODUCTION_READINESS.md` conflicts with current worktree gate result | D/E | Yes | P4R.6, P4R.8 |
| P4.6-G3 | `scripts/ci.ps1` not equivalent to CI workflow | I/D | Yes | P4R.6 |
| P4.6-G4 | Release script permits `-SkipTests`; docs overstate enforcement | D/E | Yes | P4R.6 |
| P4.7-G1 | Installer/docs command-name drift | I/D | Yes | P4R.7 |
| P4.7-G2 | Installer/version stamp drift | I/D | Yes | P4R.7 |
| P4.7-G3 | Clean-machine installation evidence missing | E | Yes | P4R.7 |
| P4.7-G4 | Application backup/restore documentation missing | E/D | Yes | P4R.3, P4R.7 |
| P4.7-G5 | Packaged-binary repeatability not evidenced | E | Yes | P4R.7 |
| P4.8-G1 | Stale/conflicting release docs in root/dist | D | Yes | P4R.8 |
| P4.8-G2 | Phase 3 acceptance documentation conflict | D/E | Yes | P4R.4, P4R.8 |
| P4.8-G3 | Phase 4 scope/status record stale relative to authorised audit | D/E | Yes | P4R.8 |
| P4.8-G4 | Platform/runner and test-count claims stale | D | Yes | P4R.8 |
| P4.8-G5 | Status labels diverge across major docs | D | Yes | P4R.5, P4R.8 |

**Primary-class summary:** 40 findings total; implementation/control gaps and registered risks are concentrated in P4R.1–P4R.3, documentation/status defects in P4R.5–P4R.8, and evidence gaps in P4R.1, P4R.3–P4R.8. No finding is closed by P4R.0.

---

## 5. Owner decision register — five Phase 2 risks

No disposition is selected by the agent. The owner must select one option per risk.

### 5.1 Risk 1 — DB errors inside handlers

**Audit status:** Open; narrowed in Phase 3 example only.

| Option | Selection |
|---|---|
| Remediate | [ ] |
| Accept with documented justification and compensating controls | [ ] |
| Require further evidence before deciding | [ ] |

**Owner justification / compensating controls:** ______________________________________

### 5.2 Risk 2 — Handler path escape

**Audit status:** Open; lexical validation only, no canonicalization/symlink proof.

| Option | Selection |
|---|---|
| Remediate | [ ] |
| Accept with documented justification and compensating controls | [ ] |
| Require further evidence before deciding | [ ] |

**Owner justification / compensating controls:** ______________________________________

### 5.3 Risk 3 — Cache bounds/eviction

**Audit status:** Open; unbounded handler cache.

| Option | Selection |
|---|---|
| Remediate | [ ] |
| Accept with documented justification and compensating controls | [ ] |
| Require further evidence before deciding | [ ] |

**Owner justification / compensating controls:** ______________________________________

### 5.4 Risk 4 — Handler timeout/cancellation

**Audit status:** Open; no request deadline or safe cancellation.

| Option | Selection |
|---|---|
| Remediate | [ ] |
| Accept with documented justification and compensating controls | [ ] |
| Require further evidence before deciding | [ ] |

**Owner justification / compensating controls:** ______________________________________

### 5.5 Risk 5 — JS/Rust backend parity

**Audit status:** Open; handlers execute via VM only.

| Option | Selection |
|---|---|
| Remediate | [ ] |
| Accept with documented justification and compensating controls | [ ] |
| Require further evidence before deciding | [ ] |

**Owner justification / compensating controls:** ______________________________________

**Owner name:** ____________________________________________________________________  
**Signature:** _____________________________________________________________________  
**Date:** __________________________________________________________________________

---

## 6. NDB driver-support decision record

**Audit finding:** `docs/06-ndb.md:3` describes four supported drivers; `docs/16-troubleshooting.md:7` says PostgreSQL is not implemented / only SQLite is live; `dist/PRODUCTION_READINESS.md:17` claims multi-driver support. Verified Phase 4 evidence covers SQLite only.

| Option | Selection |
|---|---|
| Implement and verify PostgreSQL/MySQL/MariaDB support in an explicitly approved work package | [ ] |
| Narrow all support claims to drivers actually implemented and verified | [ ] |
| Require further driver-specific evidence before deciding | [ ] |

**Owner decision / scope limits:** __________________________________________________

**Owner name:** ____________________________________________________________________  
**Signature:** _____________________________________________________________________  
**Date:** __________________________________________________________________________

No driver decision is made by P4R.0. P4R.3 must not claim non-SQLite production support without driver-specific evidence.

---

## 7. Acceptance and Git traceability decisions outstanding

### 7.1 Phase 3 acceptance

| Item | Status |
|---|---|
| Checklist decision | `Accept with documented exceptions` recorded |
| Owner name | Blank |
| Signature | Blank |
| Date | Blank |
| Verification/readiness docs | Still describe acceptance as pending in places |
| Agent action permitted | None; do not sign on owner's behalf |

### 7.2 C5 Clippy closure acceptance

| Item | Status |
|---|---|
| C5 report owner acceptance block | Blank and unchecked |
| Owner message in session | “Accepted - proceed to next phase” was treated as closure acceptance but not recorded as a signature |
| Agent action permitted | None; do not fabricate signature/date |

### 7.3 Git traceability

| Item | Status |
|---|---|
| HEAD | Unchanged at baseline |
| Staged changes | None |
| Working tree | Dirty with previously authorised work |
| Green Clippy gate | Applies only to working tree, not committed HEAD |
| Agent action permitted | Prepare recommendation only; no stage, commit, tag, push or reset |

**Future Git authorisation recommendation (prepared, not executed):** before any commit, the owner should explicitly identify which tracked source/test changes and which untracked reports/examples are authorised for inclusion, and separately authorise the exact Git operations. Until then, every report must state that the verified state is uncommitted.

---

## 8. Remediation dependency map

| Package | Depends on | Blocks / informs | Key decision gate |
|---|---|---|---|
| P4R.0 | None | All packages | Owner review of baseline and decision register |
| P4R.1 | P4R.0; owner dispositions for five risks | P4R.2, P4R.4, P4R.8 | No risk remediation without chosen disposition |
| P4R.2 | P4R.0; P4R.1 security decisions | P4R.4, P4R.8 | GET/POST-only stays a limitation unless separately approved |
| P4R.3 | P4R.0; NDB driver decision; P4R.1 DB-error disposition | P4R.4, P4R.7, P4R.8 | Implement drivers only if explicitly approved; otherwise narrow claims |
| P4R.4 | P4R.0; P4R.1 rollback/DB evidence; P4R.2 HTTP behavior | P4R.8 | Phase 3 checklist signing is owner-only |
| P4R.5 | P4R.0; verified current code/tests | P4R.8 | Diagnostic snapshot corpus only if approved |
| P4R.6 | P4R.0; C0–C5 reports; final source state after earlier packages | P4R.8 | No CI weakening; no commit/stage |
| P4R.7 | P4R.0; authoritative version decision; owner-approved platforms | P4R.8 | Do not claim untested OS support |
| P4R.8 | All prior packages and owner dispositions | Final owner review | No release/production declaration |

**Overlap note:** P4R.1 and P4R.2 both cover timeout/cancellation, cache and path containment. P4R.1 should establish risk dispositions and security acceptance criteria; P4R.2 should implement framework hardening only where approved, without duplicating or reverting P4R.1 changes.

---

## 9. Public API and compatibility risks

| Area | Existing / proposed change | Compatibility risk | Owner approval needed? |
|---|---|---|---|
| Error APIs | C1 already changed `Diagnostic::error` and builders to `Box<Self>`, introduced `DiagnosticResult<T>`, changed `CliResult<T>` to `Result<T, Box<CliError>>`, and changed `json_diagnostics` input | Documented public API change; downstream callers must adapt | Already authorised under C1; further changes require new approval |
| DB error mapping | P4R.1/P4R.3 may add structured internal/server-side error details | Could change observable HTTP status/body mapping | Yes if behavior changes |
| Handler path containment | P4R.1/P4R.2 may reject previously accepted non-canonical paths | Intended security behavior change; migration guidance needed | Yes |
| Cache controls | P4R.1/P4R.2 may add capacity/eviction/reload semantics | Cached-program lifetime and invalidation behavior could change | Yes |
| Deadline/cancellation | P4R.1/P4R.2 may add request timeouts | Slow handlers may begin failing where they previously completed | Yes |
| NDB value types | P4R.3 should define/document conversion; changing runtime types would be breaking | Would affect API consumers | Yes before any behavior change |
| CLI command names | P4R.7 may add/remove aliases `nxlc`, `nxl`, `nexora` | Scripts and docs depend on names | Yes |
| Version metadata | P4R.7 must establish authoritative version before reconciliation | Arbitrary version changes could misrepresent release state | Yes |
| Documentation status labels | P4R.5/P4R.8 changes are non-code but acceptance-sensitive | Must not mark unsupported features implemented | Owner review recommended |

Any proposed breaking public API change must stop and seek owner approval before implementation.

---

## 10. Proposed finding-to-change-to-test traceability

Indicative only; no changes authorised by P4R.0.

| Finding group | Expected change area | Expected verification |
|---|---|---|
| P4.1-G1..G7, G9 | `specifications/language-conformance.md`, `docs/04-language-reference.md`, `IMPLEMENTATION_STATUS.md`, conformance tests | A5/A6/A7 plus new matrix-drift assertions |
| P4.1-G8 | `docs/26-diagnostics.md`, diagnostic tests | Diagnostic snapshot/golden corpus if approved |
| P4.2-G1 | Documentation/framework limitation record | Existing route tests; no native PUT/PATCH/DELETE unless approved |
| P4.2-G2..G4, P4.5-R2..R4 | `compiler/src/web.rs`, `handler.rs`, `runtime.rs`, config/docs | Adversarial path, cache, timeout and concurrency tests |
| P4.2-G5, P4.4-G2 | HTTP/API tests | Phase 2/Phase 3 targeted suites plus added edge cases |
| P4.3-G1..G3 | `docs/06-ndb.md`, `docs/16-troubleshooting.md`, backup/restore docs, possibly `compiler/src/ndb.rs` | SQLite integration plus backup/restore tests; driver-specific tests only if approved |
| P4.3-G4, P4.5-R1 | NDB/VM/handler error mapping | DB connection/query/transaction/rollback failure tests and response-leak checks |
| P4.5-R5 | Backend capability documentation and conformance tests | Shared-behavior parity tests only where demonstrated; otherwise VM-only documentation |
| P4.6-G1..G4 | C0–C5 reconciliation docs, `scripts/ci.ps1`, release scripts | Exact Clippy gate, CI-equivalence checks, release script dry review |
| P4.7-G1..G5 | Installers, CLI help, docs, version metadata, verify-install scripts | Clean-machine install/run/uninstall evidence on approved platforms |
| P4.8-G1..G5 | README, readiness/release docs, dist snapshots, acceptance records | Cross-document consistency review and release-package integrity checks |

---

## 11. Exact files expected to change in each work package

These are **expected primary files**, not an authorisation to change them. Final scope must be approved package by package.

### P4R.1 — Security risk remediation
```text
compiler/src/web.rs
compiler/src/handler.rs
compiler/src/vm.rs
compiler/src/ndb.rs
compiler/src/runtime.rs
compiler/src/diagnostic.rs
compiler/tests/phase_2_handler_tests.rs
compiler/tests/phase_3_task_api_tests.rs
new security regression test target(s), if approved
PROGRAMME_B_PHASE_4R_SECURITY_REMEDIATION_REPORT.md
```

### P4R.2 — NUF/HTTP runtime hardening
```text
compiler/src/web.rs
compiler/src/handler.rs
compiler/src/runtime.rs
compiler/src/openapi.rs
compiler/src/project.rs
compiler/src/cli.rs
compiler/tests/phase_2_handler_tests.rs
compiler/tests/phase_3_task_api_tests.rs
docs/07-nuf.md
PROGRAMME_B_PHASE_4R_NUF_HARDENING_REPORT.md
```

### P4R.3 — NDB and data operations
```text
compiler/src/ndb.rs
compiler/src/project.rs
compiler/src/cli.rs
docs/06-ndb.md
docs/16-troubleshooting.md
new backup/restore documentation
examples/task-management-api/README.md
NDB/data integration test target(s)
PROGRAMME_B_PHASE_4R_NDB_AND_DATA_OPERATIONS_REPORT.md
```

### P4R.4 — Task API and Phase 3 acceptance
```text
compiler/tests/phase_3_task_api_tests.rs
examples/task-management-api/handlers/*.nxl
examples/task-management-api/README.md
PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md
PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md (owner-controlled fields only)
PROGRAMME_B_PHASE_4R_TASK_API_VERIFICATION_REPORT.md
```

### P4R.5 — Language conformance and documentation
```text
specifications/language-conformance.md
specifications/language-specification.md
specifications/nxl-grammar.ebnf
docs/04-language-reference.md
docs/26-diagnostics.md
IMPLEMENTATION_STATUS.md
PRODUCTION_READINESS.md
compiler/tests/module_3_1_a5_tests.rs
compiler/tests/module_3_1_a6_tests.rs
compiler/tests/module_3_1_a7_tests.rs
new diagnostic golden/snapshot corpus, if approved
PROGRAMME_B_PHASE_4R_LANGUAGE_AND_DOCUMENTATION_REPORT.md
```

### P4R.6 — CI and quality traceability
```text
scripts/ci.ps1
scripts/package-release.ps1
scripts/package-release.sh
docs/14-testing-performance-ci.md
docs/18-contributing-release.md
PRODUCTION_READINESS.md
README.md
CLIPPY_REMEDIATION_C0_BASELINE_REPORT.md through C5 (read/reconcile; do not weaken)
PROGRAMME_B_PHASE_4R_CI_AND_TRACEABILITY_REPORT.md
```

### P4R.7 — Installation and operational repeatability
```text
install/windows-x64/install.ps1
install/unix/install.sh
dist/windows-x64/install.ps1
compiler/src/cli.rs
docs/01-getting-started.md
docs/02-installation.md
docs/03-cli-reference.md
docs/platform-support.md
README.md
CHANGELOG.md
RELEASE_NOTES.md
scripts/verify-install.ps1
scripts/verify-install.sh
dist/** documentation and metadata as authorised
PROGRAMME_B_PHASE_4R_INSTALLATION_AND_OPERATIONS_REPORT.md
```

### P4R.8 — Release documentation and final verification
```text
README.md
PRODUCTION_READINESS.md
CHANGELOG.md
RELEASE_NOTES.md
FINAL_RELEASE_REPORT.md
IMPLEMENTATION_STATUS.md
dist/** as authorised
specifications/language-conformance.md
PROGRAMME_B_PHASE_2_FORMAL_ACCEPTANCE_CHECKLIST.md (read/reconcile)
PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md (read/reconcile)
PROGRAMME_B_PHASE_4_AUDIT_REPORT.md (read/reconcile)
all P4R.1–P4R.7 reports
updated audit finding disposition register
PROGRAMME_B_PHASE_4R_FINAL_VERIFICATION_REPORT.md
PROGRAMME_B_PHASE_4R_FINAL_CLOSURE_REPORT.md
```

---

## 12. P4R.0 conclusion and stop gate

P4R.0 has reproduced the repository baseline, preserved the existing work, captured the full working-tree diff and file-level hashes, confirmed formatting/Clippy/test results, classified all 40 audit findings, prepared the five-risk owner decision register, prepared the NDB driver decision record, and documented acceptance and Git-traceability decisions still outstanding.

**No implementation, remediation, risk closure, acceptance signing, release declaration or further work package has started.**

**Stop gate:** await owner review and explicit written approval before P4R.1 or any subsequent package.

---

## 13. P4R.0 post-report integrity

After creating this report, the baseline was rechecked:

```text
HEAD:                         2203d916c4874e8bda020d1e089ee4cbc3a9493c
Branch:                       main
Staged diff:                  empty
Short status lines:           53 (52 baseline + this new report)
Pre-existing file hashes:     480 of 480 unchanged
New files:                    1 (PROGRAMME_B_PHASE_4R_BASELINE_AND_DECISION_REGISTER.md)
Removed files:                0
Git mutations:                none
```

This confirms P4R.0 changed no pre-existing repository file and preserved all previously authorised working-tree changes.