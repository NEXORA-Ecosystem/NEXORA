# CI Remediation Baseline Report

## Scope / authority
- Programme: NEXORA CI Remediation (CR.4 continuation + CR.5)
- Repository: `C:\xampp\htdocs\nxl`
- Cargo workspace: `C:\xampp\htdocs\nxl\compiler`
- Branch: `main`
- Authorised baseline: `14bab338a010fad926d26e3724db26440e9c5a80` (`Update Nexora`, 2026-12-20 05:05:00 +0100) ? confirmed present.
- Supersedes prior expected baseline: `ea75c7e060d1a791d95626bba254b816ac2e19cd` (owner-authorised).

## Baseline integrity (captured at CR.5 start)
- Command: `cd C:\xampp\htdocs\nxl; git branch --show-current; git rev-parse HEAD; git status --short; git status`
- Result:
  - Branch: `main`
  - HEAD: `14bab338a010fad926d26e3724db26440e9c5a80`
  - Status at CR.5 start (not clean): modified `compiler/tests/language_frontend_tests.rs` (approved CR.4 test-only adjustment, uncommitted); untracked 6 CR report files from CR.4. No other modified/staged files.
- Existing work preserved: all 6 CR reports and all prior temp logs under `C:\Users\mirro\AppData\Local\Temp\opencode\cr4_*` preserved; no files deleted/reset.

## Toolchain (local)
- `rustc +stable-x86_64-pc-windows-msvc -V` => `rustc 1.100.0 (0ef1bc386 2026-11-09)` (exit 0)
- `cargo +stable-x86_64-pc-windows-msvc -V` => `cargo 1.100.0 (3acc79c0c 2026-11-05)` (exit 0)

## Safety / constraints observed
- No Git operations performed (no stage/commit/push/pull/merge/rebase/stash/branch/checkout/reset/tag/history rewrite).
- No CI/gate weakening, no advisory suppression, no test skipping/ignoring/loosening.
- No production/API/semantic/DB/language/VM/Node/dependency/workflow changes.
- Source/test changes made under explicit owner approval only:
  - CR.4 (approved): `compiler/tests/language_frontend_tests.rs` (`js_backend_emits_native_for_of_loop` only) ? aligns expectation with CR.3 per-loop binding names while preserving native for-of assertion.
  - CR.5 (this session, approved narrowly scoped): `compiler/tests/web_tests.rs` (`response()` helper only) ? hardened client-side request/response handling in test harness to tolerate Windows peer-close race (see CR4 report). No production code changed.

## Final working-tree status (after CR.5)
- `git status --short`: `M compiler/tests/language_frontend_tests.rs`, `M compiler/tests/web_tests.rs`, `?? CI_REMEDIATION_BASELINE_REPORT.md`, `?? CI_REMEDIATION_FINAL_REPORT.md`, `?? CR1_DEPENDENCY_SECURITY_REPORT.md`, `?? CR2_DATABASE_HANDLE_REMEDIATION_REPORT.md`, `?? CR3_VM_NODE_PARITY_REMEDIATION_REPORT.md`, `?? CR4_INTEGRATED_VERIFICATION_REPORT.md`
- No other files modified.

## Prior evidence logs preserved (not rerun unless noted)
- `cr4_*` logs (CR.4 continuation) preserved.
- Pre-continuation: `cr1_audit1.log`, `cr1_audit2.log`, `cr2_p15.log`, `cr3_nested.log`.

## CR.5 evidence logs
- `cr5_web_single.log`, `cr5_web_all.log`, `cr5_web_threads1.log`, `cr5_web_repeat_1..5.log`
- `cr5_web_single_after.log`, `cr5_web_all_after.log`, `cr5_web_threads1_after.log`, `cr5_web_single_repeat_1..5.log`, `cr5_web_all_after3.log`
- `cr5_nls_repeat_1..5.log`, `cr5_nls.log`
- `cr5_fmt.log`, `cr5_fmt2.log`, `cr5_clippy.log` (failed on unused import before fix), `cr5_clippy2.log`, `cr5_fmt_check2.log`
- `cr5_audit.log`, `cr5_release.log`, `cr5_frontend.log`, `cr5_nested.log`, `cr5_p15.log`, `cr5_p15_serial.log`
- `cr5_workspace.log` (full workspace, EXIT 0)
- CI metadata: `cr5_ci_jobs.json`, `cr5_win_job_logs.txt` (403), `cr5_ubuntu_job_logs.txt` (403), `cr5_macos_job_logs.txt` (403)

## CR.6 repository integrity and evidence (current session)
- Repository path confirmed: `C:\xampp\htdocs\nxl`.
- Branch: `main`; actual HEAD: `bfa391a03d1702c83b6eaf560f7b24b6f3446c63`; parent: `e1b8648742450ca3631ed7f2c8f676b19c17ff94`; HEAD date: `2026-12-20T17:25:47+01:00`.
- CR.6 start status: `git status --short --branch --untracked-files=all` produced only `## main...origin/main`; no modified, staged, or untracked files. `git diff --cached --stat` was empty.
- CR.4/CR.5 changes and the six CR reports were already committed in `e1b8648` (`git diff --name-status 14bab338..e1b8648`); `bfa391a` only deleted `final_prompt.txt`, `httpserver.txt`, `verdict_prompt.txt`.
- Compiler tree blob is identical at `e1b8648` and HEAD (`f6eb598d2c1670b99990a66189cfcdd062758c27`); `.github/workflows/ci.yml` blob is identical (`2aed6f938876095d5d0388a4bbce4a66707d98e2`). The later HEAD macOS failure is therefore not explained by a compiler or workflow change after the all-green run.
- Prior CR.4/CR.5 logs and all six reports were preserved; no files were deleted, reset, or overwritten by the assistant.
- **No Git operations performed** in CR.6 (no stage/commit/push/pull/merge/rebase/stash/branch/checkout/reset/tag/history rewrite).
- Authenticated log access unavailable: `gh` CLI absent, no `GH_TOKEN`, `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN`, or `GITHUB_API_TOKEN` in the environment.
- Job-log attempts for `156104743823` (Windows), `156104743835` (Ubuntu), `156104743852` (macOS), and `156336411359` (HEAD macOS) all returned HTTP 403 `Must have admin rights to Repository.` (`cr6_log_access.txt`, `cr6_job_logs_*.txt`). The job HTML also displays `Sign in to view logs`; check-run annotations contain only generic exit-code notices, no test name or stack trace.
- Owner commands required for full diagnosis: `gh auth login --scopes repo,actions:read`, then `gh run view 50591012680 --repo NEXORA-Ecosystem/NEXORA --log`, and `gh run view 50665116787 --repo NEXORA-Ecosystem/NEXORA --log --job 156336411359`.
- Local platform availability: Windows host with stable MSVC toolchain; `wsl.exe` exists but no installed distro; Docker not installed. Ubuntu and macOS were not available locally.
- CR.6 evidence files preserved under `C:\Users\mirro\AppData\Local\Temp\opencode\`: `cr6_test_diffs.txt`, `cr6_log_access.txt`, `cr6_job_logs_*.txt`, `cr6_orig-*_job.html`, `cr6_head-macos_job.html`, and `cr6_*2.log` / `cr6_local_checks_summary2.txt` for fresh local checks.

## CR.7 baseline (current session)
- Re-confirmed: path `C:\xampp\htdocs\nxl`, branch `main`, HEAD `bfa391a03d1702c83b6eaf560f7b24b6f3446c63`, parent `e1b8648742450ca3631ed7f2c8f676b19c17ff94`.
- Working tree at CR.7 start: 6 modified CR reports (uncommitted CR.6 in-place updates), no staged files, no untracked files. This is the documented CR.6 outcome, preserved.
- Toolchain: `rustc 1.100.0` / `cargo 1.100.0`; toolchains `stable-x86_64-pc-windows-gnu` (active default) and `stable-x86_64-pc-windows-msvc`.
- Log access: `gh` not installed; no GitHub token variables; job-log API HTTP 403 (`Must have admin rights to Repository.`); job page requires sign-in.
- No Git operations performed in CR.7. CR.7 evidence directory: `C:\Users\mirro\AppData\Local\Temp\opencode\cr7\`.
- CR.7 disposition: **PARTIALLY COMPLETE - ROOT CAUSE UNRESOLVED / AUTHENTICATED CI EVIDENCE BLOCKED** (`CR7_MACOS_CI_ROOT_CAUSE_REPORT.md`).

## CR.8 baseline (current session)
- Re-confirmed: path `C:\xampp\htdocs\nxl`, branch `main`, HEAD `bfa391a03d1702c83b6eaf560f7b24b6f3446c63` (`Update Nexora`), parent `e1b8648`.
- Working tree: 6 modified CR reports + untracked `CR7_MACOS_CI_ROOT_CAUSE_REPORT.md` (preserved CR.6/CR.7 report work); no staged files; no source changes. No Git operations performed.
- Access status unchanged: `gh` not installed; no GitHub token variables; job-log API HTTP 403; job page requires sign-in. macOS environment not available locally.
- Recurrence metadata: only one run exists on `bfa391a` (`50665116787`, attempt 1, no rerun) - recurrence cannot be measured without an owner-triggered rerun.
- CR.8 evidence directory: `C:\Users\mirro\AppData\Local\Temp\opencode\cr8\`.
- CR.8 disposition: **PARTIALLY COMPLETE - AUTHENTICATED LOG ACCESS BLOCKED** (`CR8_MACOS_CI_LOG_AND_RECURRENCE_REPORT.md`).
