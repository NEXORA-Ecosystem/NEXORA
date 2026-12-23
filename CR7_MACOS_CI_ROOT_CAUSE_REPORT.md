# CR7 macOS CI Root Cause Report

**Programme:** Cross-Platform CI Remediation | **Task:** CR.7
**Repository:** `NEXORA-Ecosystem/NEXORA` | **Local:** `C:\xampp\htdocs\nxl` | **Branch:** `main`
**Failed CI run:** `50665116787` | **Failed macOS job:** `156336411359`
**Green comparison run:** `50663704876` (HEAD `e1b8648`)

Finding labels: VERIFIED, REPRODUCED, NOT REPRODUCED, INFERRED, UNVERIFIED, BLOCKED.

## 1. Executive summary

The exact macOS failure could **not** be identified. Authenticated GitHub Actions log access is unavailable in this environment (`gh` is not installed and no GitHub token exists), and the job-log API returns HTTP 403 (`Must have admin rights to Repository.`), while the job page states `Sign in to view logs`. All non-log evidence that can be obtained was obtained and is consistent with an intermittent failure rather than a content regression: the compiler tree, CI workflow, and lockfile are byte-identical between the green run `50663704876` (`e1b8648`) and the red run `50665116787` (`bfa391a`); the only commit delta is the deletion of three root-level prompt text files. The failing step is `Run cargo test --workspace --no-fail-fast` (exit code 101); the failing test target and test name are **BLOCKED**. No speculative code change was made.

Root-cause classification: **UNKNOWN / INSUFFICIENT EVIDENCE (BLOCKED)**.

## 2. Repository integrity and baseline

| Item | Result | Label |
|---|---|---|
| Repository path | `C:\xampp\htdocs\nxl` | VERIFIED |
| Branch | `main` | VERIFIED |
| HEAD | `bfa391a03d1702c83b6eaf560f7b24b6f3446c63` | VERIFIED |
| HEAD parent | `e1b8648742450ca3631ed7f2c8f676b19c17ff94` | VERIFIED |
| Working tree | 6 modified CR reports (uncommitted CR.6 in-place updates); no staged files; no untracked files | VERIFIED |
| Rust / Cargo | `rustc 1.100.0 (0ef1bc386 2026-11-09)` / `cargo 1.100.0 (3acc79c0c 2026-11-05)` | VERIFIED |
| Toolchains | `stable-x86_64-pc-windows-gnu` (active, default), `stable-x86_64-pc-windows-msvc` | VERIFIED |
| macOS environment | Not available on this Windows host | BLOCKED |

- The working-tree changes are the documented CR.6 report updates, preserved as required; no source file is modified.
- No Git operations were performed in CR.7 (read-only `status`, `rev-parse`, `show`, `diff` only).
- Evidence directory: `C:\Users\mirro\AppData\Local\Temp\opencode\cr7\` (`cr7_integrity.txt`, `cr7_log_access.txt`, `cr7_macos_job_logs_403.txt`, `cr7_jobs_*.json`, `cr7_artifacts_*.json`).

## 3. CI history

| Run | Commit | Ubuntu test | macOS test | Windows test | Other jobs | Evidence |
|---|---|---|---|---|---|---|
| `50591012680` | `14bab338` | FAILURE | FAILURE | FAILURE | SUCCESS | VERIFIED via unauthenticated jobs API |
| `50663704876` | `e1b8648` | SUCCESS | SUCCESS | SUCCESS | SUCCESS | VERIFIED via unauthenticated jobs API |
| `50665116787` | `bfa391a` | SUCCESS | **FAILURE** | SUCCESS | SUCCESS | VERIFIED via unauthenticated jobs API |

The run-level conclusions are VERIFIED from GitHub's public API. The per-test causes are BLOCKED.

## 4. Authenticated log retrieval status

- `gh --version`: `GH_NOT_INSTALLED` (VERIFIED).
- `gh auth status`: not runnable; no `gh` (BLOCKED).
- Token environment variables `GH_TOKEN`, `GITHUB_TOKEN`, `GH_ENTERPRISE_TOKEN`, `GITHUB_API_TOKEN`: all absent (VERIFIED).
- `GET https://api.github.com/repos/NEXORA-Ecosystem/NEXORA/actions/jobs/156336411359/logs`: HTTP 403, body `{"message": "Must have admin rights to Repository.", "status": "403"}` (VERIFIED, `cr7_macos_job_logs_403.txt`).
- Job HTML page for `156336411359`: displays `Sign in to view logs` (VERIFIED).

Owner commands required:

```powershell
gh auth login --scopes repo,actions:read
gh run view 50665116787 --repo NEXORA-Ecosystem/NEXORA --log --job 156336411359
gh run view 50665116787 --repo NEXORA-Ecosystem/NEXORA
gh run view 50663704876 --repo NEXORA-Ecosystem/NEXORA
```

No token was requested, displayed, stored, or transmitted.

## 5. Exact failure details

| Field | Value | Label |
|---|---|---|
| Failing workflow step | `Run cargo test --workspace --no-fail-fast` (step 4) | VERIFIED |
| Step window | 2026-12-20T18:45:54Z -> 2026-12-20T18:48:01Z (127 s) | VERIFIED |
| Process exit code | 101 (check-run annotation `Process completed with exit code 101.`) | VERIFIED |
| Failing test target | Unknown | BLOCKED |
| Failing test name | Unknown | BLOCKED |
| Complete error message / stack trace | Unknown; annotations contain no test name or trace | BLOCKED |
| macOS runner image / version | Not observable; job label `macos-latest`, runner name `GitHub Actions 1000000041`; annotation warns macOS arm64 runners may queue longer | UNVERIFIED |
| Rust / Cargo on runner | Installed by `dtolnay/rust-toolchain@stable`; exact version not observable without logs | UNVERIFIED |
| Installed toolchain components | Not observable without logs | UNVERIFIED |
| Failure phase (compile / link / test / cleanup) | Unknown. Exit 101 is produced by cargo both for a test failure and for a compile error, so the exit code alone does not distinguish them | UNVERIFIED |
| Failure category (timeout / assertion / panic / termination / FS / network) | Unknown | BLOCKED |

No log content is inferred.

## 6. Successful-versus-failed run comparison

| Input | Green run `50663704876` (`e1b8648`) | Red run `50665116787` (`bfa391a`) | Label |
|---|---|---|---|
| Commit delta | - | only `final_prompt.txt`, `httpserver.txt`, `verdict_prompt.txt` deleted (`git show --stat bfa391a`) | VERIFIED |
| `compiler` tree diff | - | `git diff --exit-code e1b8648 bfa391a -- compiler` => EXIT 0 (empty) | VERIFIED |
| Workflow blob `.github/workflows/ci.yml` | `2aed6f938876095d5d0388a4bbce4a66707d98e2` | same blob | VERIFIED |
| Lockfile `compiler/Cargo.lock` | `6fe5e58db40682197521772c82953dd3f1fab353` | same blob | VERIFIED |
| macOS runner instance | `GitHub Actions 1000000038` | `GitHub Actions 1000000041` | VERIFIED |
| macOS runner image version | not observable | not observable | BLOCKED |
| Rust/Cargo version on runner | not observable | not observable | BLOCKED |
| Environment variables | not observable | not observable | BLOCKED |
| Test order / parallelism | not observable (cargo default parallelism) | not observable | BLOCKED |
| Network/FS-dependent tests involved | Unknown | Unknown | BLOCKED |
| Artifacts | 0 | 0 | VERIFIED |
| macOS test step duration | 104 s, SUCCESS | 127 s, FAILURE | VERIFIED |

Identical compiler files do not prove identical runner conditions: the two runs executed on different runner instances, and runner image/toolchain versions are not observable without logs. No difference in repository content that could affect compilation or tests was found.

## 7. Root-cause classification

**Classification: UNKNOWN / INSUFFICIENT EVIDENCE (BLOCKED).**

The failure is not labelled intermittent merely because another commit passed: the repository-content comparison above (VERIFIED) shows the two runs executed identical compiler, tests, workflow, and lockfile, so the failure cannot be attributed to a code change between them. That is evidence of a non-deterministic or environment-dependent cause, but it does not identify which one.

Alternative explanations considered (all UNVERIFIED, none eliminable without logs):

1. Flaky/timing-sensitive test on macOS (e.g. socket or stdio races) - UNVERIFIED.
2. macOS-specific filesystem or networking behaviour - UNVERIFIED.
3. Runner image/toolchain difference or runner infrastructure fault - UNVERIFIED.
4. Compilation or linking failure specific to the macOS toolchain - UNVERIFIED.
5. Resource exhaustion or timeout on the runner - UNVERIFIED.

Evidence that would eliminate the uncertainty: the full job log (test target, test name, panic message, backtrace), the runner image version, and the Rust toolchain version reported in the log.

## 8. Reproduction results

| Attempt | Result | Label |
|---|---|---|
| Exact failing test targeted | Impossible - test not identified | BLOCKED |
| macOS local reproduction | Impossible - no macOS environment available | BLOCKED |
| Windows full workspace (`cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast`) during CR.6 | EXIT 0, 53 targets, `1329 passed; 0 failed; 0 ignored` | NOT REPRODUCED (Windows only; not macOS evidence) |

Windows results are not presented as macOS reproduction.

## 9. Remediation decision

No remediation was performed or is currently justified:

- No log evidence establishes a defect, so no speculative source or test change was made.
- No workflow or dependency change is proposed; either would require separate owner approval in any case.
- The decision path is blocked pending authenticated logs.

## 10. Files changed

- Source/test/workflow/dependency files: none.
- Reports: this new report `CR7_MACOS_CI_ROOT_CAUSE_REPORT.md`; the existing `CI_REMEDIATION_FINAL_REPORT.md` and `CI_REMEDIATION_BASELINE_REPORT.md` are updated in place with CR.7 status. The other four reports already carry the CR.6 CI evidence and are unchanged in CR.7.

## 11. Commands and test results

| Command | Exit | Result | Label |
|---|---:|---|---|
| `git rev-parse HEAD` / `HEAD^` | 0 | `bfa391a...` / `e1b8648...` | VERIFIED |
| `git diff --exit-code e1b8648 bfa391a -- compiler` | 0 | empty diff | VERIFIED |
| `git rev-parse <commit>:.github/workflows/ci.yml` | 0 | identical blob both commits | VERIFIED |
| `git rev-parse <commit>:compiler/Cargo.lock` | 0 | identical blob both commits | VERIFIED |
| `curl .../actions/jobs/156336411359/logs` | 403 | `Must have admin rights to Repository.` | BLOCKED |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` (CR.6, HEAD) | 0 | pass | VERIFIED (Windows) |
| `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` (CR.6) | 0 | pass | VERIFIED (Windows) |
| `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` (CR.6) | 0 | 230 deps, no advisories | VERIFIED (Windows) |
| `cargo +stable-x86_64-pc-windows-msvc build --release` (CR.6) | 0 | pass | VERIFIED (Windows) |
| `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` (CR.6) | 0 | 53 targets, 1329 passed, 0 failed | VERIFIED (Windows) |

## 12. Remaining limitations

- No authenticated GitHub access; no macOS host; no Linux host (no WSL distro, no Docker).
- Runner image, toolchain versions, and the failing test remain unknown.
- The macOS failure may recur on any future run; its frequency is unknown.

## 13. Release-readiness implications

No release-readiness, production-readiness, or Programme B closure claim is made. A red macOS CI leg on current HEAD means cross-platform test status is not currently all-green, even though the identical tree passed earlier.

## 14. Owner decision required

1. Authenticate GitHub CLI (`gh auth login --scopes repo,actions:read`) or provide a read-only token in the environment, then request the CR.7 log retrieval to continue.
2. Decide whether to re-run the macOS CI job on `bfa391a` to measure recurrence (CI re-run is an owner action; the assistant must not trigger workflow changes or Git operations).
3. Approve any remediation only after the failing test is identified from logs.

## Disposition

**PARTIALLY COMPLETE - ROOT CAUSE UNRESOLVED / AUTHENTICATED CI EVIDENCE BLOCKED.**

## CR.8 continuation

- Authenticated access re-checked on 2026-12-22: `gh` still not installed, no GitHub token variables, job-log API HTTP 403 (VERIFIED). No logs retrieved; the CR.7 findings stand unchanged.
- Public API metadata: only one run exists on `bfa391a` (`50665116787`, `run_attempt=1`, `previous_attempt_url=null`); no rerun has been attempted, so recurrence is unmeasured (VERIFIED).
- No new comparison was needed; the CR.7 compiler/workflow/lockfile identity findings remain VERIFIED.
- CR.8 report: `CR8_MACOS_CI_LOG_AND_RECURRENCE_REPORT.md` (disposition: PARTIALLY COMPLETE - AUTHENTICATED LOG ACCESS BLOCKED).

## CR.9 continuation (authenticated failure details supplied by owner)

- The owner supplied the authenticated macOS log details in the CR.9 brief: failing test `project_tests::multi_file_runs_identically_on_both_runtimes`, location `compiler/tests/language_frontend_tests.rs:1195:9`, assertion `left == right` with `left: ["42"]` and `right: ["8"]`, target totals `129 passed; 1 failed`, runner macOS 26.7.3 ARM64.
- Mapping (VERIFIED from the test source at lines 1179-1198): `left` is the VM output and `right` is the Node.js stdout lines. So the VM produced `42` and the JS runtime produced `8`.
- This resolves the CR.7 section 5 items "failing test target", "failing test name" and "error message" from BLOCKED. Log retrieval itself remains unavailable in this environment (no `gh`, no token, API 403).
- Root-cause investigation and remediation are recorded in `CR9_MULTI_FILE_RUNTIME_PARITY_REMEDIATION_REPORT.md`.
- Follow-up (owner push `fe5bfd1`): CI run `51188526469` passed all 7 jobs, including `test (macos-latest)` job `158101269109` (VERIFIED at job level via the public API). The macOS failure has not recurred on the fixed source; root cause remains INFERRED because the per-test log is still not retrievable here.
