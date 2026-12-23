# Programme C1 Test and Validation Report

**Programme:** NEXORA Programme C | **Phase:** C1
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **Baseline HEAD:** `fe5bfd1`
**Companion documents:** `PROGRAMME_C1_IMPLEMENTATION_REPORT.md`, `PROGRAMME_C1_SECURITY_REMEDIATION_REPORT.md`, `PROGRAMME_C1_ACCEPTANCE_REPORT.md`
**Summary files:** `C:\Users\mirro\AppData\Local\Temp\opencode\c1\c1_checks_summary.txt`, `c1_validation_summary.txt`, `c1_validation_summary_final.txt`

---

## 1. Environment

| Item | Value |
|---|---|
| Host OS | Windows (win32), x86_64 |
| Toolchain | `stable-x86_64-pc-windows-msvc` (rustc 1.100.0, cargo 1.100.0) |
| Node.js | v26.13.1 (JS-backend tests actually execute) |
| macOS / Linux / Android / DB servers | Not available locally (BLOCKED) |
| Working directory | `C:\xampp\htdocs\nxl\compiler` |

## 2. Focused tests (final code)

| Command | Exit | Result | Log |
|---|---:|---|---|
| `cargo test --lib` | 0 | 52 passed; 0 failed (includes 8 session, 5 C1 policy, 1 handler-slot tests) | `c1_lib.log` / `c1v_lib2.log` |
| `cargo test --test web_tests` | 0 | 34 passed; 0 failed (incl. 413 oversized body, under-limit body) | `c1_web.log` |
| `cargo test --test nuf_tests` | 0 | 13 passed; 0 failed (incl. 504 request timeout) | `c1_nuf.log` |

Target deltas versus the `fe5bfd1` baseline: lib 38 -> 52 (+14), web 32 -> 34 (+2), nuf 12 -> 13 (+1); total +17 across the workspace (1332 -> 1349).

## 3. Full validation gates (final code)

| Gate | Command | Exit | Result | Log |
|---|---|---:|---|---|
| Formatting | `cargo +stable-...-msvc fmt --all -- --check` | 0 | pass | `c1v_fmt_check2.log` |
| Clippy | `cargo +stable-...-msvc clippy --all-targets -- -D warnings` | 0 | pass | `c1v_clippy2.log` |
| Dependency audit | `cargo +stable-...-msvc audit --no-fetch` | 0 | 230 deps scanned, no advisories | `c1v_audit.log` |
| Release build | `cargo +stable-...-msvc build --release` | 0 | pass | `c1f_release.log` |
| Full workspace | `cargo +stable-...-msvc test --workspace --no-fail-fast` | 0 | 53 targets; **1349 passed; 0 failed; 0 ignored** | `c1f_workspace.log` |

Intermediate run before the final clippy fix: workspace 1349/0 and release 0 (`c1v_workspace.log`, `c1v_release.log`); the final rerun after the refactor reproduced the same totals.

## 4. Failures encountered and resolved during the phase

| Failure | Cause | Resolution | Log |
|---|---|---|---|
| `cli_relative_paths_are_confined_to_the_working_directory` failed (`inside.starts_with(&cwd)`) | Windows `canonicalize` returns a verbatim `\\?\C:\...` path; the test compared against the raw cwd | Test now compares against a canonicalized cwd (behaviour unchanged) | `c1_lib.log` |
| Clippy `-D warnings`: `this match expression can be replaced with ?` at `nuf.rs:442` | New `SessionStore::get` used `None => return None` | Rewrote `get` with `?`; clippy and lib tests re-verified | `c1v_clippy.log` -> `c1v_clippy2.log` |

No warning was suppressed, no test ignored, no retry added.

## 5. Cross-platform validation

| Platform | Local | CI on this code |
|---|---|---|
| Windows | PASS (above) | NOT VERIFIED - this code is uncommitted |
| Ubuntu | BLOCKED (no Linux environment) | NOT VERIFIED |
| macOS | BLOCKED (no macOS environment) | NOT VERIFIED |

The last green CI run (`51188526469`, 7/7 jobs) was for `fe5bfd1`, which does **not** contain the C1 changes. **AC-15 is NOT VERIFIED**; fresh CI requires an owner commit/push.

## 6. Evidence inventory

Logs under `C:\Users\mirro\AppData\Local\Temp\opencode\c1\`: `c1_lib.log`, `c1_web.log`, `c1_nuf.log`, `c1v_fmt_check.log`, `c1v_fmt_check2.log`, `c1v_clippy.log`, `c1v_clippy2.log`, `c1v_audit.log`, `c1v_release.log`, `c1v_workspace.log`, `c1v_lib2.log`, `c1f_release.log`, `c1f_workspace.log`, plus the three summary files.

## 7. Validation conclusion

All locally executable gates pass on the final code with exact counts recorded. Cross-platform acceptance remains open pending a CI run on a commit containing this work.
