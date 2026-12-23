# CR9 Multi-File Runtime Parity Remediation Report

**Programme:** Cross-Platform CI Remediation | **Task:** CR.9
**Repository:** `NEXORA-Ecosystem/NEXORA` | **Local:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **HEAD:** `bfa391a`
**Failed CI run:** `50665116787` | **Failing test:** `project_tests::multi_file_runs_identically_on_both_runtimes`

Finding labels: VERIFIED, REPRODUCED, NOT REPRODUCED, INFERRED, BLOCKED.

## 1. Repository baseline

| Item | Value | Label |
|---|---|---|
| Path | `C:\xampp\htdocs\nxl` | VERIFIED |
| Branch / HEAD | `main` / `bfa391a03d1702c83b6eaf560f7b24b6f3446c63` (`Update Nexora`) | VERIFIED |
| Parent | `e1b8648742450ca3631ed7f2c8f676b19c17ff94` | VERIFIED |
| Working tree at CR.9 start | 6 modified CR reports; untracked `CR7_...`, `CR8_...` reports; no source changes; nothing staged | VERIFIED |
| Toolchain | rustc 1.100.0 / cargo 1.100.0; `stable-x86_64-pc-windows-msvc` used | VERIFIED |
| Host | Windows; Node.js v26.13.1 available; no macOS, no Linux (no WSL distro, no Docker) | VERIFIED |

No Git operation was performed in CR.9 (read-only inspection only). All existing reports and owner work were preserved.

## 2. Original macOS failure evidence

Owner-supplied from the authenticated macOS GitHub Actions log (run `50665116787`, job `156336411359`, macOS 26.7.3 ARM64):

| Field | Value | Label |
|---|---|---|
| Test target | `language_frontend_tests` | Owner-supplied |
| Failing test | `project_tests::multi_file_runs_identically_on_both_runtimes` | Owner-supplied |
| Location | `compiler/tests/language_frontend_tests.rs:1195:9` | VERIFIED against source (the assertion at that line) |
| Assertion | `left == right` failed | Owner-supplied |
| `left` | `["42"]` | Owner-supplied |
| `right` | `["8"]` | Owner-supplied |
| Target totals | `129 passed; 1 failed` | Owner-supplied |

Authenticated log retrieval remains unavailable in this environment: `gh` is not installed, no GitHub token exists, and the job-log API returns HTTP 403 (BLOCKED, as recorded in `CR7_...` and `CR8_...` reports). The values above are therefore owner-supplied evidence, not independently fetched here.

## 3. Failing test source and execution flow

Source: `compiler/tests/language_frontend_tests.rs`, `mod project_tests`, lines 1179-1198 (VERIFIED):

```rust
fn multi_file_runs_identically_on_both_runtimes() {
    if !nxl_compiler::runtime::Runtime::node_available() { return; }
    let dir = write_project(&[
        ("src/app/math.nxl", "fn add(a: Int, b: Int) -> Int { return a + b; }"),
        ("src/main.nxl", "import app.math;\nprint(math.add(40, 2));"),
    ]);
    let entry = dir.join("src/main.nxl");
    let module = nxl_compiler::project::compile_project(&entry).unwrap();
    let vm_result = nxl_compiler::vm::execute(&module).expect("VM should run");
    let node_result = nxl_compiler::runtime::run_module(&module).expect("Node should run");
    let node_lines: Vec<&str> = node_result.stdout.lines().collect();
    assert_eq!(vm_result.output, node_lines);      // line 1195
    assert_eq!(vm_result.output, vec!["42"]);       // line 1196
    std::fs::remove_dir_all(&dir).ok();
}
```

Flow: the fixture is written to a unique temp directory; the project is compiled once into a NIR module; the VM executes it; the JS backend compiles the same module and `runtime::run_module` executes it through Node; the VM output is compared with Node stdout lines.

## 4. VM output

`["42"]` - VERIFIED locally on Windows and matching the owner-supplied macOS `left`. The VM evaluates `40 + 2` correctly.

## 5. JavaScript output

`["8"]` on macOS (owner-supplied `right`). Locally on Windows the JS path produced `42`: the exact test passed 5/5 repeated runs (NOT REPRODUCED on Windows).

## 6. Root cause

**INFERRED (strong, not confirmed on macOS): cross-test contamination through a non-unique temporary JS filename in `compiler/src/runtime.rs`.**

Evidence chain:

1. Before this CR, `execute_js` wrote each program to `nxl_runtime_<subsec_nanos>.js` - the only discriminator was a timestamp fraction (VERIFIED in source).
2. That name is not unique under concurrency. Experiment (`cr9\clock_collision.rs`, Windows): 8 threads x 20,000 calls of `SystemTime::now().subsec_nanos()` produced **3,002 duplicate values out of 160,000 calls** (VERIFIED; `cr9\clock_collision.exe` output).
3. Tests inside one binary run in parallel threads and share this mechanism. In the same binary, `return_from_inside_loop_matches_vm` (line 1475) executes a program that prints exactly `8` (VERIFIED in source).
4. On a name collision, one test overwrites the other's file between write and Node execution, so the multi-file test receives the other test's stdout - precisely `["8"]` - while the VM correctly reports `["42"]`.

Alternative explanations considered:

- Multi-file import/JS-emission defect: less likely - the same test passed on the same macOS platform in the green run `50663704876` (`e1b8648`) with an identical compiler tree, and passes repeatedly on Windows; a deterministic code defect would not produce exactly another test's expected value.
- Numeric formatting or argument passing: would not turn `40 + 2` into exactly `8` = `f(4) * 2` from another fixture.
- macOS-specific filesystem behaviour: possible contributing factor (temp dir), but the contamination mechanism explains the observed value exactly.

Unresolved uncertainty: the actual macOS log lines showing which file/Node invocation produced `8` were not retrievable here; the collision on macOS was not directly observed.

## 7. Affected source files

- `compiler/src/runtime.rs` - `execute_js` temporary-file naming (defect).
- `compiler/tests/language_frontend_tests.rs` - regression tests only.

## 8. Correction details

Minimal fix in `compiler/src/runtime.rs`:

```rust
fn temp_js_path() -> std::path::PathBuf {
    static TEMP_JS_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let id = TEMP_JS_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::env::temp_dir().join(format!("nxl_runtime_{}_{id}.js", std::process::id()))
}
```

`execute_js` now calls `temp_js_path()`. The process id separates concurrent processes and an atomic counter separates threads within a process, so names are unique by construction. No execution semantics, arguments, environment, timeout, output handling, or cleanup were changed; no test was weakened, skipped, or retried.

## 9. Regression tests

| Test | File | What it proves | Result |
|---|---|---|---|
| `temporary_js_paths_are_unique_across_threads` | `compiler/src/runtime.rs` (unit) | 16 threads x 1,000 calls yield 16,000 distinct paths | PASS (`cr9_unit_tmp_paths.log`) |
| `parallel_js_runs_keep_their_own_output` | `compiler/tests/language_frontend_tests.rs` | 8 threads x 5 Node executions each assert their own stdout - actual runtime behaviour | PASS, 4.44 s (`cr9_parallel_js.log`) |
| `multiple_modules_run_identically_on_both_runtimes` | same | VM/JS parity across two imported modules with cross-file calls | PASS (`cr9_multi_module.log`) |
| `multi_file_runs_identically_on_both_runtimes` (pre-existing) | same | Original failing test unchanged | PASS 5/5 repeats (`cr9_multi_file.log`) |

The full frontend target now reports `132 passed; 0 failed` (was 130) - VERIFIED.

## 10. Validation commands and results

All commands in `C:\xampp\htdocs\nxl\compiler` with `+stable-x86_64-pc-windows-msvc` (Windows MSVC only):

| Command | Exit | Result | Log |
|---|---:|---|---|
| `fmt --all -- --check` | 0 | pass | - |
| `clippy --all-targets -- -D warnings` | 0 | pass | `cr9_clippy.log` |
| `test --lib temporary_js_paths_are_unique_across_threads` | 0 | 1 passed | `cr9_unit_tmp_paths.log` |
| `test --test language_frontend_tests project_tests::multi_file_runs_identically_on_both_runtimes -- --exact` | 0 | 1 passed (also 5/5 repeated) | `cr9_multi_file.log` |
| `test --test language_frontend_tests project_tests::multiple_modules_run_identically_on_both_runtimes -- --exact` | 0 | 1 passed | `cr9_multi_module.log` |
| `test --test language_frontend_tests parallel_js_runs_keep_their_own_output -- --exact` | 0 | 1 passed | `cr9_parallel_js.log` |
| `test --test language_frontend_tests` | 0 | 132 passed; 0 failed | `cr9_frontend.log` |
| `test --workspace --no-fail-fast` | 0 | 53 targets; 1332 passed; 0 failed; 0 ignored | `cr9_workspace.log` |
| `build --release` | 0 | pass | `cr9_release.log` |

Summary: `C:\Users\mirro\AppData\Local\Temp\opencode\cr9\cr9_checks_summary.txt`.

## 11. Cross-platform verification

| Platform | Status | Label |
|---|---|---|
| Windows x86_64 MSVC | Full local validation passed (above) | VERIFIED |
| macOS ARM64 | CI run `51188526469` on `fe5bfd1` (contains this fix): `test (macos-latest)` job `158101269109` SUCCESS, step `cargo test --workspace --no-fail-fast` success | VERIFIED at job level (per-test log not retrievable here) |
| Ubuntu / Linux | CI run `51188526469`: `test (ubuntu-latest)` job `158101269111` SUCCESS | VERIFIED at job level |

Windows-only validation is not represented as cross-platform certification; the macOS and Ubuntu statements rest on CI job conclusions for the pushed commit, not on local execution. `macos-latest` resolves to Apple Silicon (arm64) per the runner notice previously observed in the annotations.

## 12. Remaining risks

- The root cause is INFERRED from strong evidence; the macOS log itself was not examined here, so a different macOS-only cause cannot be fully excluded.
- The fix removes a measured non-uniqueness defect regardless of whether it was the macOS trigger; collision probability with the old scheme was empirically non-zero.
- Other known instability (intermittent NLS stdio empty responses) is unrelated and unresolved.
- The macOS CI leg has not been re-run, so recurrence is unmeasured.

## 13. Final disposition

**COMPLETE - macOS ARM64 CI VALIDATION PASSED; ROOT CAUSE REMAINS INFERRED (NOT LOG-CONFIRMED).**

- Owner committed and pushed the fix as `fe5bfd1bf729355328f381b7825aeb88fb530db0`.
- CI run `51188526469` on `fe5bfd1` passed all 7 jobs, including the macOS, Ubuntu, and Windows test legs (VERIFIED at job level via the public API).
- The original macOS failure was not reproduced locally, and the specific per-test log for the new run is not retrievable in this environment; the inference that the temp-file collision caused the macOS failure is therefore strengthened by the passing run but not proven line-by-line.
- No recurrence of the macOS failure was observed on the fixed source. One passing run does not statistically prove the flake is gone.
