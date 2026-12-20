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
