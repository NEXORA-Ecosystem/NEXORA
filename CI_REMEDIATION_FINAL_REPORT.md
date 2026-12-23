# CI Remediation Final Report

## Final disposition
**PARTIALLY COMPLETE ? macOS INTERMITTENT CI FAILURE UNRESOLVED; LOG ACCESS BLOCKED.**

CR.6 established materially stronger cross-platform evidence than CR.5: CI run `50663704876` on `e1b8648` (the commit containing the CR.4/CR.5 test changes and these reports) passed **all seven jobs**, including the Ubuntu, Windows, and macOS test legs. The current HEAD (`bfa391a`) has an identical compiler tree, yet its run `50665116787` failed only `test (macos-latest)` with exit code 101 ? i.e. an intermittent macOS failure, not a content regression between those commits. The specific failing test is still unknown because job logs require authentication (HTTP 403 `Must have admin rights to Repository`; no `gh` CLI or token in this environment). Fresh local Windows verification in CR.6 is fully green: `fmt` 0, `clippy` 0, `audit --no-fetch` 0, release build 0, and full workspace EXIT 0 with 53 targets, `1329 passed; 0 failed; 0 ignored`. No Git operations were performed in CR.6.

## Baseline integrity
- Branch: `main`
- Actual HEAD: `14bab338a010fad926d26e3724db26440e9c5a80` (`Update Nexora`)
- Initial working-tree status (CR.5 start): modified `compiler/tests/language_frontend_tests.rs`; untracked 6 CR report files; otherwise clean.
- Final working-tree status: modified `compiler/tests/language_frontend_tests.rs`, modified `compiler/tests/web_tests.rs`; untracked 6 CR report files. No other files modified.
- Files modified (actual, uncommitted): `compiler/tests/language_frontend_tests.rs` (CR.4 approved), `compiler/tests/web_tests.rs` (CR.5 approved). No production source files modified.
- Confirmation: **No Git operations performed** (no stage/commit/push/pull/merge/rebase/stash/branch/checkout/reset/tag/history rewrite).

## Root causes

| Failure | Confirmed cause / status | Evidence |
|---|---|---|
| CR.1 dependency audit (RUSTSEC/yanked) | Fixed in baseline commit (deps bumped) | `cr1_audit1.log` (EXIT 1, vulnerabilities/warnings) -> `cr1_audit2.log`/`cr4_audit.log`/`cr5_audit.log` (EXIT 0) |
| CR.2 P15 DB handle lifecycle (Ubuntu) | Fixed in baseline commit (monotonic AtomicI64 handle IDs; no reuse) | `compiler/src/stdlib.rs`; `cr4_p15.log`/`cr4_p15_serial.log`/`cr5_p15.log`/`cr5_p15_serial.log` all EXIT 0, 16/16 |
| CR.3 nested for-in VM/Node mismatch | Fixed in baseline commit (per-loop unique JS bindings) | `compiler/src/backend.rs`; `cr4_nested.log`/`cr5_nested.log` EXIT 0; frontend 130/130 post-edit |
| CR.4 frontend expectation mismatch (`js_backend_emits_native_for_of_loop`) | Fixed (test-only, approved): test hardcoded old non-unique binding name after CR.3 rename | `cr4_frontend.log` EXIT 101 (129/1) -> `cr4_frontend_after_edit.log`/`cr5_frontend.log` EXIT 0 (130/0) |
| Windows `web_tests::a_wrong_method_on_a_routed_page_path_is_method_not_allowed` ConnectionAborted(10053) | Confirmed test-harness race: client panicked on Windows peer-close during request write/read when server returned 405/closed early. Not a production routing defect. | `cr5_web_all.log` EXIT 101 (31/1, panic at `web_tests.rs:180:37`); isolated/threads=1/repeats passed; post-fix full target+threads=1+repeats+workspace pass |
| `nls_tests::the_language_server_answers_over_stdio` empty stdio responses (earlier workspace) | Intermittent / unresolved by reproduction (no confirmed root cause) | `cr4_workspace.log` failed once (19/1); `cr4_workspace_after_edit.log` 20/0; `cr4_nls_rerun.log`, `cr5_nls.log`, 5x `cr5_nls_repeat_*` all 20/0; CR.5 workspace 20/0 |
| GitHub Actions test (ubuntu/macos/windows) failures, run 50591012680 | **Unresolved / not diagnosable** (job logs HTTP 403; no gh auth) | `cr5_ci_jobs.json` shows all 3 test jobs failed at `cargo test --workspace --no-fail-fast`; `cr5_*_job_logs.txt` HTTP 403 |

## Changes (minimal)

| File | Change | Production/test | Justification |
|---|---|---|---|
| `compiler/tests/language_frontend_tests.rs` (`js_backend_emits_native_for_of_loop`) | Assert native for-of with matching per-loop `__nxl_item_<suffix>` / `__nxl_seq_<suffix>` and `__nxl_iter(` | Test-only | Preserves original purpose; aligns with approved CR.3 unique-binding fix; no weakening. |
| `compiler/tests/web_tests.rs` (`response()` helper) | Tolerate benign Windows `ConnectionAborted/ConnectionReset/BrokenPipe` on request-body write and response read loop | Test-only harness | Confirmed OS-level close race caused spurious panic; all HTTP assertions unchanged. No production code touched. |

No dependency, workflow, API, DB, VM/Node, language-semantic, or production code changes.

## Verification (local Windows, MSVC stable, compiler dir)

| Command | Platform | Exit | Passed/Failed | Evidence |
|---|---|---:|---|---|
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | Windows local | 0 | pass | `cr5_fmt_check2.log` |
| `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | Windows local | 0 | pass | `cr5_clippy2.log` |
| `cargo +stable-x86_64-pc-windows-msvc audit` | Windows local | 0 | no vulns (230 deps scanned) | `cr5_audit.log` |
| `cargo +stable-x86_64-pc-windows-msvc build --release` | Windows local | 0 | pass | `cr5_release.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test language_frontend_tests` | Windows local | 0 | 130 passed; 0 failed | `cr5_frontend.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test language_frontend_tests nested_for_in_loops_match_vm -- --nocapture` | Windows local | 0 | 1 passed; 0 failed | `cr5_nested.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test programme_b_p15_tests -- --nocapture` | Windows local | 0 | 16 passed; 0 failed | `cr5_p15.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test programme_b_p15_tests -- --test-threads=1` | Windows local | 0 | 16 passed; 0 failed | `cr5_p15_serial.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --nocapture` | Windows local | 0 | 32 passed; 0 failed | `cr5_web_all_after3.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --test-threads=1` | Windows local | 0 | 32 passed; 0 failed | `cr5_web_threads1_after.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test nls_tests -- --nocapture` | Windows local | 0 | 20 passed; 0 failed | `cr5_nls.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` | Windows local | 0 | 1329 passed; 0 failed; 0 ignored (53 targets) | `cr5_workspace.log` |

### CR.6 fresh reruns (HEAD `bfa391a`, Windows x86_64 MSVC)

| Command | Platform | Exit | Passed/Failed | Evidence |
|---|---|---:|---|---|
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | Windows local | 0 | pass | `cr6_fmt2.log` |
| `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | Windows local | 0 | pass | `cr6_clippy2.log` |
| `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` | Windows local | 0 | 230 deps, no vulns | `cr6_audit2.log` |
| `cargo +stable-x86_64-pc-windows-msvc build --release` | Windows local | 0 | pass (7m 32s) | `cr6_release2.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` | Windows local | 0 | 1329 passed; 0 failed; 0 ignored (53 targets) | `cr6_workspace2.log` |

- One earlier CR.6 audit attempt without `--no-fetch` failed only on a crates.io registry fetch timeout; the cached-advisory rerun passed with no advisory.
- Ubuntu/macOS could not be executed locally (no WSL distro, no Docker, Windows host).

## CI

| Run ID | Commit SHA | Created | Ubuntu test | macOS test | Windows test | Notes |
|---|---|---|---|---|---|---|
| 50591012680 | `14bab338a010fad926d26e3724db26440e9c5a80` | 2026-12-20T06:25:32Z | FAILURE | FAILURE | FAILURE | All non-test jobs SUCCESS. All 3 test jobs failed at `cargo test --workspace --no-fail-fast`. Job logs inaccessible (HTTP 403). Run predates CR.4/CR.5 test fixes; cannot validate fixes. |
| 50663704876 | `e1b8648742450ca3631ed7f2c8f676b19c17ff94` | 2026-12-20T18:32:28Z | SUCCESS | SUCCESS | SUCCESS | Entire run SUCCESS (all 7 jobs), on the commit containing the CR.4/CR.5 test changes and reports. |
| 50665116787 | `bfa391a03d1702c83b6eaf560f7b24b6f3446c63` | 2026-12-20T18:45:44Z | SUCCESS | FAILURE | SUCCESS | Only macOS test leg failed (job `156336411359`, exit code 101). Owner later supplied the authenticated log details: `project_tests::multi_file_runs_identically_on_both_runtimes`, VM `["42"]` vs Node `["8"]`. |
| 51188526469 | `fe5bfd1bf729355328f381b7825aeb88fb530db0` | 2026-12-22T22:38:39Z | SUCCESS | SUCCESS | SUCCESS | Post-CR.9-fix run: all 7 jobs SUCCESS (macOS test job `158101269109`, Ubuntu `158101269111`, Windows `158101269107`). |

**CI-history interpretation (CR.6/CR.9):** the all-platform green run on `e1b8648` shows the CR.4/CR.5 test fixes passed CI on Ubuntu, Windows, and macOS. The macOS-only failure on the later `bfa391a` run involved an identical compiler tree, i.e. an intermittent macOS failure; CR.9 identified its most likely cause (non-unique temp JS filenames) from owner-supplied authenticated log details, applied a minimal fix, and the post-fix run `51188526469` is green on all three platforms. Per-test log confirmation of the exact original failure remains unavailable in this environment.

**No new CI run was executed by the assistant** (no commit/push performed; owner authorisation required). The runs above were pushed by the repository owner.

## Acceptance criteria

| Criterion | Status |
|---|---|
| Frontend test adjustment passes | PASS (local) |
| Nested-loop VM/Node parity passes | PASS (local) |
| P15 tests pass normal + serialized | PASS (local) |
| Web tests pass reliably without weakening assertions | PASS (local, including threads=1/repeats/workspace) |
| NLS tests pass reliably / instability resolved with evidence | INTERMITTENT (not reproduced; no confirmed fix) |
| Formatting passes | PASS (local) |
| Clippy `-D warnings` passes | PASS (local) |
| Dependency audit passes | PASS (local; CI job pass) |
| Release build passes | PASS (local) |
| Full workspace tests pass | PASS (local Windows) |
| Ubuntu test job passes | PASS on run `50663704876` (`e1b8648`); also SUCCESS on current HEAD run `50665116787` |
| macOS test job passes | PASS on run `50663704876` (`e1b8648`); INTERMITTENT FAILURE on current HEAD run `50665116787` (identical compiler tree; logs 403) |
| Windows test job passes | PASS on run `50663704876` (`e1b8648`); also SUCCESS on current HEAD run `50665116787` |
| All 6 reports accurate | PASS |
| No unauthorised Git operations | PASS |

## Reports
- `CI_REMEDIATION_BASELINE_REPORT.md`
- `CR1_DEPENDENCY_SECURITY_REPORT.md`
- `CR2_DATABASE_HANDLE_REMEDIATION_REPORT.md`
- `CR3_VM_NODE_PARITY_REMEDIATION_REPORT.md`
- `CR4_INTEGRATED_VERIFICATION_REPORT.md`
- `CI_REMEDIATION_FINAL_REPORT.md`

## Limitations / required next actions
- Obtain authenticated GitHub Actions logs for the macOS failure in run `50665116787` (job `156336411359`) and for run `50591012680` jobs `156104743823`/`156104743835`/`156104743852`. Owner commands: `gh auth login --scopes repo,actions:read`, then `gh run view 50665116787 --repo NEXORA-Ecosystem/NEXORA --log --job 156336411359`.
- Re-run the macOS test leg (or CI) after logs are available; if it reproduces, diagnose from logs and propose a minimal evidence-based fix.
- Ubuntu/macOS local execution still requires an actual Linux/macOS environment; CI remains the only cross-platform evidence.

## Publication recommendation (CR.6/CR.7)
- At CR.6 start, no uncommitted work remained: the CR.4/CR.5 test changes and all six reports had been committed and pushed by the owner in `e1b8648`; `bfa391a` only deleted three root prompt text files. HEAD is level with `origin/main`.
- The six reports were then updated in place (CR.6 evidence, CR.7 notes) and are now uncommitted working-tree modifications; `CR7_MACOS_CI_ROOT_CAUSE_REPORT.md` is a new untracked report.
- Recommendation: do **not** publish further changes until the intermittent macOS failure is diagnosed from authenticated logs. No staging, commit, or push is proposed or authorised.

## CR.7 status (macOS root-cause investigation)
- Authenticated log access remains unavailable (`gh` not installed; no GitHub token; job-log API HTTP 403). The failing test target/name and root cause are **BLOCKED**.
- Non-log comparison (VERIFIED): `compiler` tree, `.github/workflows/ci.yml` blob and `compiler/Cargo.lock` blob are identical between the green run `50663704876` (`e1b8648`) and the red run `50665116787` (`bfa391a`); macOS runner instances differed (`1000000038` vs `1000000041`); no artifacts exist for either run.
- Classification: UNKNOWN / INSUFFICIENT EVIDENCE. No speculative remediation performed. See `CR7_MACOS_CI_ROOT_CAUSE_REPORT.md`.
- CR.7 disposition: **PARTIALLY COMPLETE - ROOT CAUSE UNRESOLVED / AUTHENTICATED CI EVIDENCE BLOCKED.**

## CR.8 status (authenticated log retrieval and recurrence verification)
- GitHub CLI still not installed; no GitHub token in environment; job-log API still HTTP 403 `Must have admin rights to Repository.` (VERIFIED). No log content obtained; exact failing test remains BLOCKED.
- Recurrence: the public API shows exactly one run on `bfa391a` (`50665116787`, attempt 1, no rerun). A rerun is an owner write action and was not triggered; recurrence rate remains unknown.
- No source, test, workflow, dependency, or CI configuration change was made. Root-cause classification remains UNKNOWN / INSUFFICIENT EVIDENCE.
- CR.8 disposition: **PARTIALLY COMPLETE - AUTHENTICATED LOG ACCESS BLOCKED** (`CR8_MACOS_CI_LOG_AND_RECURRENCE_REPORT.md`).

## CR.9 status (multi-file VM/JS parity)
- Authenticated macOS failure details (owner-supplied): `project_tests::multi_file_runs_identically_on_both_runtimes` at `language_frontend_tests.rs:1195:9`, VM `["42"]` vs Node `["8"]`, `129 passed; 1 failed`.
- Root cause (INFERRED, strong): temporary JS file names in `compiler/src/runtime.rs` used only `subsec_nanos`, so parallel tests could overwrite each other's program. Experiment: 3,002 duplicate timestamps in 160,000 concurrent calls (VERIFIED non-uniqueness). `return_from_inside_loop_matches_vm` in the same binary prints exactly `8` (VERIFIED).
- Correction (minimal): `temp_js_path()` now uses process id + atomic counter. No assertions weakened, no retries, no tests skipped.
- New regression tests: `temporary_js_paths_are_unique_across_threads`, `parallel_js_runs_keep_their_own_output`, `multiple_modules_run_identically_on_both_runtimes`.
- Local Windows validation (all exit 0): fmt, clippy, focused tests, frontend target `132 passed; 0 failed`, full workspace `53 targets; 1332 passed; 0 failed`, release build.
- macOS ARM64 validation: PASS after owner push `fe5bfd1` - CI run `51188526469` passed all 7 jobs including `test (macos-latest)` (`158101269109`), `test (ubuntu-latest)` (`158101269111`) and `test (windows-latest)` (`158101269107`) at job level (VERIFIED via public API).
- CR.9 disposition: **COMPLETE - macOS ARM64 CI VALIDATION PASSED; ROOT CAUSE REMAINS INFERRED (NOT LOG-CONFIRMED)** (`CR9_MULTI_FILE_RUNTIME_PARITY_REMEDIATION_REPORT.md`).

**No production-readiness, release-readiness, or Programme B closure claim is made.**
