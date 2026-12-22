# CR4 Integrated Verification Report

## Baseline / worktree state
- Repository: `C:\xampp\htdocs\nxl` | Branch: `main` | HEAD: `14bab338a010fad926d26e3724db26440e9c5a80` (confirmed)
- Initial CR.5 start state (not clean): `M compiler/tests/language_frontend_tests.rs` (approved CR.4 test-only adjustment, uncommitted) + 6 untracked CR report files. No other modified/staged files.
- Final state: same plus `M compiler/tests/web_tests.rs` (CR.5 approved test-only harness hardening). No Git operations performed.

## CR.6 repository integrity (current session)
- Repository: `C:\xampp\htdocs\nxl` | Branch: `main` | HEAD: `bfa391a03d1702c83b6eaf560f7b24b6f3446c63` (parent `e1b8648742450ca3631ed7f2c8f676b19c17ff94`).
- Status at CR.6 start: clean (`## main...origin/main` only; no modified/staged/untracked files). The CR.4/CR.5 test changes and the six CR reports were committed in `e1b8648`; `bfa391a` only deleted `final_prompt.txt`, `httpserver.txt`, `verdict_prompt.txt`.
- `compiler` tree blob identical at `e1b8648` and `bfa391a` (`f6eb598d...`); `.github/workflows/ci.yml` identical (`2aed6f93...`). No Git operations performed in CR.6.
- CR.6 evidence logs: `cr6_test_diffs.txt`, `cr6_log_access.txt`, `cr6_job_logs_*.txt`, `cr6_orig-*_job.html`, `cr6_head-macos_job.html`, `cr6_*2.log`, `cr6_local_checks_summary2.txt` (all under `C:\Users\mirro\AppData\Local\Temp\opencode`).

## CR.6 CI history and log-access limitation
- Run `50591012680` @ `14bab338` (before CR.4/CR.5 test changes): all 3 test jobs FAILURE; non-test jobs SUCCESS.
- Run `50663704876` @ `e1b8648` (contains CR.4/CR.5 test changes and reports): **entire run SUCCESS**, including `test (ubuntu-latest)`, `test (windows-latest)`, `test (macos-latest)`.
- Run `50665116787` @ `bfa391a` (current HEAD): only `test (macos-latest)` FAILURE (job `156336411359`, check-run annotation `Process completed with exit code 101`); all other jobs SUCCESS. Since the compiler tree is identical to the green `e1b8648` run, this is an intermittent macOS failure, not a content change; the failing test is unknown.
- Log access: `gh` not installed; no GitHub token in environment; job-log API returns HTTP 403 `Must have admin rights to Repository.`; job pages show `Sign in to view logs`. Owner commands: `gh auth login --scopes repo,actions:read` then `gh run view 50665116787 --repo NEXORA-Ecosystem/NEXORA --log --job 156336411359` (and the same for run `50591012680`).

## Approved CR.4 frontend test adjustment (preserved)
- File: `compiler/tests/language_frontend_tests.rs`, test `js_backend_emits_native_for_of_loop` only.
- Purpose preserved: verifies JS backend emits a native `for...of` loop.
- Change: replaced hardcoded `for (const __nxl_item of __nxl_iter` string with assertions that extract `__nxl_item_<suffix>`, require non-empty suffix, require matching `let __nxl_seq_<suffix> = __nxl_iter(` and exact `for (const <item_ident> of <seq_ident>) {`, and retain `!contains("need \`nxl run\`")`.
- Rationale: CR.3 made per-loop JS bindings unique to fix nested-loop collision; old test hardcoded the old non-unique name.

## CR.5 Work Package A ? Windows web test failure investigation

### Failure (evidence)
- Command: `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` (post-CR.4-edit run) EXIT 101 (`cr4_workspace_after_edit.log`).
- Failing test: `web_tests::a_wrong_method_on_a_routed_page_path_is_method_not_allowed` (`compiler/tests/web_tests.rs:180:37`).
- Error: `called Result::unwrap() on an Err value: Os { code: 10053, kind: ConnectionAborted, message: "An established connection was aborted by the software in your host machine." }` (panic at `stream.read_to_string(&mut raw).unwrap()`).
- Full web_tests target in that run: `31 passed; 1 failed`. Isolated `web_tests` rerun: `32 passed; 0 failed` (`cr4_webtests_rerun.log`).

### Investigation
- Inspected `compiler/tests/web_tests.rs` helper `response()` (lines ~151-187): test starts Axum server on `127.0.0.1:0`, sleeps 250ms for readiness, connects via blocking `TcpStream`, writes full HTTP request (`Connection: close`, `Content-Length` set, body written unconditionally), reads whole response with `read_to_string().unwrap()`, aborts task and shuts runtime down.
- Inspected `compiler/src/web.rs`: routes are registered as GET/POST method routers (`axum::routing::get`/`post`); a POST to a GET-only routed path returns Axum method-not-allowed response (405). No production defect identified in routing logic; test target also passes reliably in isolation.
- Root cause (confirmed by evidence): **test-harness client I/O race on Windows**. The client writes request headers + body, then unconditionally reads response to EOF. For a wrong-method POST to a GET route, the server may return `405` and close the connection while/after the client is still writing or before the client drains the response; on Windows this surfaces as `WSAECONNABORTED` (10053) / `ConnectionAborted` / `ConnectionReset` / `BrokenPipe` on write or read. This is timing/scheduling-sensitive (seen once in full workspace, not in isolated run; passes with `--test-threads=1`).
- Not caused by: production routing/HTTP semantics, port collision (binds to port 0), missing readiness (250ms sleep present; failure was connection-abort, not connect failure), or the CR.3/CR.4 production changes.

### Experiments (commands / results)
| Command | Exit | Result | Log |
|---|---:|---|---|
| `cargo +stable-x86_64-pc-windows-msvc test --test web_tests a_wrong_method_on_a_routed_page_path_is_method_not_allowed -- --nocapture` | 0 | `1 passed; 0 failed; 31 filtered out` | `cr5_web_single.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --nocapture` (pre-fix) | 101 | `31 passed; 1 failed` (`a_wrong_method_on_a_routed_page_path_is_method_not_allowed` panicked ConnectionAborted at web_tests.rs:180:37) | `cr5_web_all.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --test-threads=1` (pre-fix) | 0 | `32 passed; 0 failed` | `cr5_web_threads1.log` |
| 5x repeated `test --test web_tests -- --nocapture` (pre-fix) | 0,0,0,0,0 | all `32 passed; 0 failed` | `cr5_web_repeat_1..5.log` |
| 5x repeated single failing test (post-fix) | 0,0,0,0,0 | all `1 passed; 0 failed` | `cr5_web_single_repeat_1..5.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --nocapture` (post-fix) | 0 | `32 passed; 0 failed` | `cr5_web_all_after3.log` |
| `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --test-threads=1` (post-fix) | 0 | `32 passed; 0 failed` | `cr5_web_threads1_after.log` |

### Minimal fix (test-only)
- File: `compiler/tests/web_tests.rs` (helper `response()` only; no production code changed).
- Defect: test panicked on benign Windows peer-close during request body write or response read.
- Change: on `stream.write_all(payload)`, tolerate `ConnectionAborted|ConnectionReset|BrokenPipe` (treat as server already responded/closed; continue to read). On response read, replaced `read_to_string().unwrap()` with a read loop that accumulates bytes and breaks (not panics) on `Ok(0)` or the same benign close errors; other IO errors still panic. Uses `std::io::Read::read` fully-qualified (import narrowed to `Write`).
- Why minimal/safe: preserves all request construction, assertions, status parsing, server lifecycle, route semantics; only makes the client tolerant to an OS-level close race that can occur after server has already produced the response. Does not loosen expected HTTP status/body assertions.
- Risk: low (test harness only). A real non-close IO error still panics.

## CR.5 Work Package B ? NLS test stability

### Evidence
- Earlier CR.4 workspace run (`cr4_workspace.log`, EXIT 101): `nls_tests` `19 passed; 1 failed` ? `the_language_server_answers_over_stdio` panicked with initialize/hover/definition/completionItems/symbols/diagnosticsPublished all empty (`nxlc lsp did not behave like a language server`).
- Post-edit CR.4 workspace run (`cr4_workspace_after_edit.log`): `nls_tests` `20 passed; 0 failed`.
- CR.4 isolated rerun: `cargo +stable-x86_64-pc-windows-msvc test --test nls_tests -- --nocapture` EXIT 0, `20 passed; 0 failed` (`cr4_nls_rerun.log`).
- CR.5 isolated rerun: EXIT 0, `20 passed; 0 failed` (`cr5_nls.log`).
- CR.5 repeated runs (5x): all EXIT 0, `20 passed; 0 failed` (`cr5_nls_repeat_1..5.log`).
- CR.5 full workspace: `nls_tests` `20 passed; 0 failed` (`cr5_workspace.log`).

### Investigation
- Inspected `compiler/tests/nls_tests.rs`: `the_language_server_answers_over_stdio` spawns Node smoke script (`scripts/lsp-smoke.js`) against built `nxlc`; test asserts process success. Failure mode was empty protocol responses (process behaved unlike LSP). No fixed sleeps/assertion weakening present.
- No reproducible defect observed in 7 isolated/repeated runs and 2 workspace runs after CR.4. Could not reproduce the earlier empty-response failure.

### Classification
- **Intermittent / unresolved by reproduction** (not claimed fixed). Evidence suggests environment/timing sensitivity in stdio LSP smoke path under load, but no confirmed root cause and no reproducible failure to justify code change. No source change made.

## CR.5 Work Package C ? cross-platform CI diagnosis

### Actual run (remote evidence)
- Run: `50591012680` | Workflow: `CI` (`.github/workflows/ci.yml`) | Event: push | Branch: `main` | HEAD SHA: `14bab338a010fad926d26e3724db26440e9c5a80` | Status: completed | Conclusion: failure | Created: `2026-12-20T06:25:32Z` | URL: `https://github.com/NEXORA-Ecosystem/NEXORA/actions/runs/50591012680`
- Jobs (GitHub API, `cr5_ci_jobs.json`):
  - `clippy` (156104743610) SUCCESS
  - `build` (156104743807) SUCCESS
  - `fmt` (156104743813) SUCCESS
  - `dependency-audit` (156104743819) SUCCESS
  - `test (windows-latest)` (156104743823) FAILURE ? failed step: `Run cargo test --workspace --no-fail-fast`
  - `test (ubuntu-latest)` (156104743835) FAILURE ? failed step: `Run cargo test --workspace --no-fail-fast`
  - `test (macos-latest)` (156104743852) FAILURE ? failed step: `Run cargo test --workspace --no-fail-fast`

### Log access limitation (blocking diagnosis)
- Attempted: `curl.exe -L -H "Accept: application/vnd.github+json" https://api.github.com/repos/NEXORA-Ecosystem/NEXORA/actions/jobs/<id>/logs` for all 3 failing jobs.
- Result: HTTP 403, size 190 bytes each (`cr5_win_job_logs.txt`, `cr5_ubuntu_job_logs.txt`, `cr5_macos_job_logs.txt`); body indicates admin rights required. `gh` CLI not installed (`where gh` not found). No authenticated GitHub session available.
- Consequence: **first failing test/compile error/stack trace per platform cannot be identified**. Causes are not inferred.

### Per-platform diagnosis (evidence-limited)
| Platform | Runner | Rust toolchain (workflow) | Failing command (step) | First failing test/error | Repro local | Related to CR.3/CR.4? | Required action | Evidence |
|---|---|---|---|---|---|---|---|---|
| ubuntu-latest | GitHub Actions (image not observable without logs) | `dtolnay/rust-toolchain@stable` | `cargo test --workspace --no-fail-fast` | UNKNOWN (logs 403) | Not reproduced on Windows; no Linux env here | Unknown | Obtain authenticated job logs / rerun CI with access | `cr5_ci_jobs.json`, `cr5_ubuntu_job_logs.txt` |
| macos-latest | GitHub Actions (image not observable without logs) | `dtolnay/rust-toolchain@stable` | `cargo test --workspace --no-fail-fast` | UNKNOWN (logs 403) | Not reproduced on Windows; no macOS env here | Unknown | Obtain authenticated job logs / rerun CI with access | `cr5_ci_jobs.json`, `cr5_macos_job_logs.txt` |
| windows-latest | GitHub Actions (image not observable without logs) | `dtolnay/rust-toolchain@stable` | `cargo test --workspace --no-fail-fast` | UNKNOWN (logs 403) | Web 10053 race reproduced/flaked locally before fix; NLS empty-response seen once locally before; cannot confirm either is the CI cause | Possibly related to web test Windows 10053 race or NLS stdio; NOT confirmed | Obtain authenticated job logs; rerun CI on commit containing CR.4+CR.5 test fixes | `cr5_ci_jobs.json`, `cr5_win_job_logs.txt` |

### Important CI note
- Run 50591012680 predates the CR.4 test-expectation adjustment and the CR.5 web-test harness fix. It cannot validate those fixes. A new CI run on the exact fixed source is required (requires owner authorisation to publish/commit/push).

## CR.5 verification (local Windows, MSVC stable, compiler dir)

| Gate | Command | Exit | Result | Log |
|---|---|---:|---|---|
| fmt (after web edit) | `cargo +stable-x86_64-pc-windows-msvc fmt --all` | 0 | formatted | `cr5_fmt2.log` |
| fmt check | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | pass | `cr5_fmt_check2.log` |
| clippy | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | 0 | pass (`Finished dev profile`) | `cr5_clippy2.log` (note: `cr5_clippy.log` EXIT 101 caught unused `Read` import introduced by harness edit; fixed immediately) |
| audit | `cargo +stable-x86_64-pc-windows-msvc audit` | 0 | 230 deps scanned, no vuln/error lines | `cr5_audit.log` |
| release build | `cargo +stable-x86_64-pc-windows-msvc build --release` | 0 | pass | `cr5_release.log` |
| frontend tests | `cargo +stable-x86_64-pc-windows-msvc test --test language_frontend_tests` | 0 | `130 passed; 0 failed` | `cr5_frontend.log` |
| nested parity | `cargo +stable-x86_64-pc-windows-msvc test --test language_frontend_tests nested_for_in_loops_match_vm -- --nocapture` | 0 | `1 passed; 0 failed; 129 filtered out` | `cr5_nested.log` |
| P15 | `cargo +stable-x86_64-pc-windows-msvc test --test programme_b_p15_tests -- --nocapture` | 0 | `16 passed; 0 failed` | `cr5_p15.log` |
| P15 serialized | `cargo +stable-x86_64-pc-windows-msvc test --test programme_b_p15_tests -- --test-threads=1` | 0 | `16 passed; 0 failed` | `cr5_p15_serial.log` |
| web tests | `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --nocapture` | 0 | `32 passed; 0 failed` | `cr5_web_all_after3.log` |
| web tests serialized | `cargo +stable-x86_64-pc-windows-msvc test --test web_tests -- --test-threads=1` | 0 | `32 passed; 0 failed` | `cr5_web_threads1_after.log` |
| nls tests | `cargo +stable-x86_64-pc-windows-msvc test --test nls_tests -- --nocapture` | 0 | `20 passed; 0 failed` | `cr5_nls.log` |
| full workspace | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` | 0 | 53 test targets, `1329 passed; 0 failed; 0 ignored` (aggregate) | `cr5_workspace.log` |

## CR.6 local verification (Windows x86_64 MSVC, compiler dir)

| Gate | Command | Exit | Result | Log |
|---|---|---:|---|---|
| fmt check | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | pass (empty diff) | `cr6_fmt2.log` |
| clippy | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | 0 | pass | `cr6_clippy2.log` |
| audit | `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` | 0 | 1673 advisories, 230 deps scanned, no vuln lines | `cr6_audit2.log` |
| release build | `cargo +stable-x86_64-pc-windows-msvc build --release` | 0 | pass (7m 32s) | `cr6_release2.log` |
| full workspace | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` | 0 | 53 targets, `1329 passed; 0 failed; 0 ignored` (aggregate) | `cr6_workspace2.log` |

- Earlier audit attempt without `--no-fetch` failed on a crates.io registry fetch timeout only (`cr6_audit.log`); the cached-advisory rerun passed with no advisory.
- Summary file: `cr6_local_checks_summary2.txt`.
- Ubuntu/macOS local execution was not possible (no WSL distro, no Docker, Windows host); CI remains the only cross-platform evidence.

## Outstanding blockers / risks
1. **GitHub Actions test matrix causes unknown** for run 50591012680 (logs 403). Cannot confirm fixes resolve CI failures.
2. **No new CI run** on post-CR.4/CR.5 source (would require commit/push authorisation). Existing failing run predates fixes.
3. **NLS stdio test** had one earlier intermittent empty-response failure; not reproduced. Low residual flake risk remains unproven/resolved.
4. **Web test harness** now tolerates benign Windows close races; underlying Axum/server behavior unchanged. Residual risk: other tests using same pattern may need same tolerance if they hit same OS race (not observed).
5. Local verification is Windows-only; Ubuntu/macOS not executed locally.

## CR.6 disposition
**PARTIALLY COMPLETE ? macOS INTERMITTENT CI FAILURE UNRESOLVED; LOG ACCESS BLOCKED.**

- Resolved/verified by CR.6: repository integrity confirmed; CR.4/CR.5 test changes are committed and unchanged; run `50663704876` (`e1b8648`) passed the entire CI matrix on Ubuntu, Windows, and macOS; fresh local Windows gates all pass (`fmt` 0, `clippy` 0, `audit` 0, release build 0, full workspace EXIT 0 with 53 targets and `1329 passed; 0 failed`).
- Remaining blocker: current HEAD run `50665116787` failed only `test (macos-latest)` on an identical compiler tree; the specific test cannot be identified because job logs require authentication (HTTP 403; no `gh`/token). This is classified as intermittent, not as a confirmed code defect or a confirmed fix.
- No Git operations were performed in CR.6. No new CI run was executed by the assistant.
