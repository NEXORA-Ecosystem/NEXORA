# Programme B Phase 4R — P4R.7 Installation and Operations Report

**Status:** P4R.7 COMPLETE — PENDING OWNER REVIEW  
**Programme:** NEXORA Programme B Phase 4R  
**Work package:** P4R.7 — Installation and operational repeatability  
**Date:** 2026-12-19  
**Repository:** `C:\xampp\htdocs\nxl`  
**GitHub:** `https://github.com/NEXORA-Ecosystem/NEXORA`  
**Committed HEAD (unchanged):** `5240fe5b574f598e74138e2bfe14e77aec106a9d` (`main`)  
**Authorisation:** Owner selected **Remediate** for the five Phase 2 security risks and explicitly approved proceeding through P4R.7 ("approved. continue"). This report records P4R.7 execution only.

> This report is a P4R.7 reconciliation/verification artefact only. It does not declare production readiness, release readiness, sign/close Phase 3 acceptance, close Phase 2 framework-wide risks, certify clean-machine installation, certify packaged-binary repeatability beyond the evidence listed, or authorise P4R.8.

---

## 1. Scope

P4R.7 addressed Phase 4 audit P4.7 installation/operational-repeatability gaps with evidence-backed documentation/script/CLI-help reconciliation. No runtime semantics, framework behavior, or CI workflow was changed.

| Audit item | P4R.7 handling |
|---|---|
| P4.7-G1 Installer/docs command-name drift (`nexora`/`nxl` vs installed `nxlc`; help banner mismatch) | **Addressed (docs/installer/help reconciliation).** Installers and docs now consistently present `nxlc` as the installed command. Docs state `nexora` is accepted only when the binary is launched under that name (user-created alias/copy); repo installers install `nxlc` only. CLI help usage banner changed to `nxlc <COMMAND> [OPTIONS]`. |
| P4.7-G2 Version stamp drift (installers 0.1.0 vs crate/docs 0.1.1) | **Addressed for source installer scripts.** `install/windows-x64/install.ps1` and `install/unix/install.sh` now stamp `0.1.1`. Packaged `dist/windows-x64/install.ps1` was inspected but left unchanged to avoid checksum/artifact inconsistency (see residuals). |
| P4.7-G3 Clean-machine installation evidence missing/unverified | **Not closed (evidence gap).** No clean-machine install run was performed. Docs remain honest (platform support/onboarding evidence limits unchanged except command-name fixes where touched). |
| P4.7-G4 Backup/restore for application data undocumented | **Already addressed in P4R.3 (confirmed).** `docs/23-ndb-backup-restore.md` exists and is SQLite-scope-only; no P4R.7 change needed. |
| P4.7-G5 Packaged-binary repeatability evidence missing (`nxlc.exe` debug path not evidenced) | **Not closed (evidence gap).** No packaged-binary clean-run evidence added. Existing local build/test evidence was re-run in this dirty worktree (see verification), but this is not packaged clean-machine evidence. |

---

## 2. Changes made

| File | Change |
|---|---|
| `install/windows-x64/install.ps1` | Version stamp `0.1.0` -> `0.1.1`; post-install project hint uses `nxlc new console ... && nxlc run` (installed command). |
| `install/unix/install.sh` | Version stamp `0.1.0` -> `0.1.1`; post-install project hint uses `nxlc new console ... && nxlc run`. Also normalized to UTF-8 no-BOM + LF line endings after release-test failure. |
| `install/windows-x64/README.md` | Clarified installed command is `nxlc`; updated example to `nxlc new console ...`. |
| `install/unix/README.md` | Clarified installed command is `nxlc`; updated example to `nxlc new console ...`. Also normalized to UTF-8 no-BOM + LF line endings (same release-test rule as unix script assets). |
| `docs/02-installation.md` | Reconciled command-name drift: verify/uninstall guidance uses `nxlc`; explicitly states repo installers install `nxlc` only and `nexora` is a user-created alias/copy. |
| `docs/03-cli-reference.md` | Reconciled command-name wording and help-banner note (`nxlc` installed; `nexora` alias only if launched as such; usage banner currently prints `nxl <COMMAND>` historically but CLI help updated in source). |
| `docs/01-getting-started.md` | Clarified install gives `nxlc`; `nexora` only if user-created alias/copy. |
| `README.md` | Install section clarified to installed `nxlc` command name (alias/copy note) and kept platform-support link. |
| `compiler/src/cli.rs` | Help usage banner changed from `nxl <COMMAND> [OPTIONS]` to `nxlc <COMMAND> [OPTIONS]` (text-only; no command behavior change). |

### Reviewed / intentionally not changed

- `dist/windows-x64/install.ps1` and `dist/windows-x64/checksums.sha256`: **not modified**. Updating the packaged installer without rebuilding/repackaging/re-checksumming the release artifact would create an inconsistent packaged artifact. P4R.7 records this as residual traceability/packaging evidence gap.
- `docs/06-ndb.md` / `docs/23-ndb-backup-restore.md`: no P4R.7 change needed (P4R.3 already added SQLite backup/restore procedure).
- `.github/workflows/ci.yml`: unchanged.
- `scripts/package-release.ps1` / `scripts/package-release.sh`: unchanged in P4R.7 (P4R.6 already reconciled CI/guardrails).

---

## 3. Verification

### 3.1 Commands and exits

Rust commands run from `C:\xampp\htdocs\nxl\compiler` with MSVC toolchain (`+stable-x86_64-pc-windows-msvc`).

| Command | Exit | Evidence |
|---|---:|---|
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r7_fmt.log` |
| `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` (exact CI gate) | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r7_clippy.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test release_tests unix_scripts_use_unix_line_endings_and_no_bom -- --nocapture` | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r7_release_test_fix.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` (initial run) | 101 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r7_full_workspace.log` (failed on BOM in `install/unix/install.sh` introduced by P4R.7 edit) |
| `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` (after fix) | 0 | `C:\Users\mirro\AppData\Local\Temp\opencode\p4r7_full_workspace2.log` |

### 3.2 Results

| Check | Result |
|---|---:|
| fmt | pass (exit 0) |
| Exact Clippy gate (`-D warnings`) | pass (exit 0, no warnings/errors) |
| `release_tests` BOM/line-ending regression (targeted) | pass (1 passed, 0 failed) |
| Full workspace (final rerun) | 53 result blocks, **1329 passed**, 0 failed, 0 ignored, 0 filtered |

### 3.3 P4R.7-specific operational evidence (bounded)

- Source installer scripts now contain `0.1.1` and `nxlc` command hints (`install/windows-x64/install.ps1`, `install/unix/install.sh`).
- CLI help source now advertises `nxlc <COMMAND>` (`compiler/src/cli.rs`).
- No clean-machine install execution was performed.
- No packaged Windows/Linux/macOS artifact install/run was performed in a clean environment.

---

## 4. Finding dispositions

| ID | Disposition | Notes |
|---|---|---|
| P4.7-G1 | **Addressed (repo docs/scripts/help)** | Command-name drift reconciled for source installers/docs/CLI help. Remaining caveat: packaged dist installer copy not updated in this package to avoid artifact/checksum mismatch. |
| P4.7-G2 | **Partially addressed** | Source installer scripts updated to `0.1.1`; packaged `dist/windows-x64/install.ps1` remains `0.1.0` and was not re-packaged/re-checksummed. |
| P4.7-G3 | **Open (evidence gap)** | Clean-machine installation not re-verified. |
| P4.7-G4 | **Addressed (confirmed from P4R.3)** | SQLite backup/restore procedure exists (`docs/23-ndb-backup-restore.md`); non-SQLite remains unverified. |
| P4.7-G5 | **Open (evidence gap)** | No packaged-binary clean-run/repeatability proof added. |

---

## 5. Residual risks / limitations

- `dist/windows-x64/install.ps1` (packaged) still contains version `0.1.0` and old project hint; `dist/windows-x64/checksums.sha256` matches that packaged file. P4R.7 intentionally avoided mutating packaged artifact consistency without an authorised rebuild/repackage step.
- Clean-machine installation remains unverified (Windows/Linux/macOS). Onboarding/platform docs still contain this limitation.
- No packaged binary repeatability proof on a clean path/environment was produced in P4R.7.
- Help-banner/CLI naming remains partly historical in docs/examples outside the P4R.7 touched set where they use `nexora` as a user-facing alias; touched install/CLI-reference/getting-started paths were reconciled.
- The first P4R.7 full-workspace run failed due to a BOM/CRLF formatting issue introduced in `install/unix/install.sh` during editing; this was fixed and the full workspace rerun passed.

No Phase 2 risk is closed by this report.

---

## 6. Files changed for P4R.7

- `compiler/src/cli.rs` (help usage banner text only)
- `docs/01-getting-started.md`
- `docs/02-installation.md`
- `docs/03-cli-reference.md`
- `install/unix/README.md`
- `install/unix/install.sh`
- `install/windows-x64/README.md`
- `install/windows-x64/install.ps1`

No `.github/workflows/ci.yml`, no Cargo manifests, no packaged dist artifact, no runtime/framework behavior changes.

**Pre-existing uncommitted P4R.6 changes still present in worktree (not P4R.7):** `PRODUCTION_READINESS.md`, `README.md`, `docs/14-testing-performance-ci.md`, `docs/18-contributing-release.md`, `scripts/ci.ps1`, `scripts/package-release.ps1`, `PROGRAMME_B_PHASE_4R_CI_AND_TRACEABILITY_REPORT.md`.

---

## 7. Integrity

| Item | Value |
|---|---|
| HEAD | `5240fe5b574f598e74138e2bfe14e77aec106a9d` (`main`) |
| Branch | `main` |
| Staged changes | none |
| Git mutations during P4R.7 | none |
| Working tree | dirty/uncommitted (pre-existing + P4R.6/P4R.7 changes preserved) |

---

## 8. Stop gate

P4R.7 is complete and pending owner review.

**Do not begin P4R.8 or any later Phase 4R work package without separate explicit written owner authorisation.** No production readiness, release readiness, Phase 3 acceptance closure, clean-machine install certification, packaged-binary repeatability certification, or phase-closure declaration is made.
