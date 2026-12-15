# Repository-Wide Clippy Remediation — C2 Remaining Lint Report

**Status:** C2 COMPLETE — PENDING OWNER REVIEW  
**Programme:** Repository-Wide Clippy Remediation  
**Work package:** C2 — Remaining Clippy lints  
**Date:** 2026-11-30  
**Repository:** `C:\xampp\htdocs\nxl`  
**HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c` (unchanged)  
**Branch:** `main`  
**Next action:** stop for owner review; C3 remains unauthorised

> C2 is authorized by the owner instruction `approved - proceed`. No Git mutation was performed. Existing authorised
> uncommitted Phase 2 and Phase 3 work was preserved. A pre-change backup of `compiler/src` and `compiler/tests` was
> stored outside the repository at `C:\Users\mirro\AppData\Local\Temp\opencode\c2_pre_backup`.

---

## 1. Scope and finding inventory

C2 addresses every Clippy finding that remained after C1. C1 left 16 library-target findings; once those were resolved,
Clippy proceeded to the test targets and exposed six additional latent findings that had been masked by the earlier
library compilation failure.

| Metric | C0 baseline | After C1 | After C2 |
|---|---:|---:|---:|
| Total Clippy findings | 294 | 16 reported (+ 6 latent in test targets) | 0 |
| `result_large_err` | 278 | 0 | 0 |
| Non-large library lints | 16 | 16 | 0 |
| Latent test-target lints | not visible | 6 | 0 |
| Clippy exit code | 101 | 101 | **0** |

The six latent findings were: `needless_borrows_for_generic_args` (3) in `phase_3_task_api_tests.rs`,
`collapsible_match` (2) in `nir_validation_tests.rs`, and `err_expect` (1) in `compiler_tests.rs`. They are included in
C2 because the exact CI command uses `--all-targets` and must pass with `-D warnings`.

---

## 2. Changes by lint

### 2.1 Library source (`compiler/src`)

| Lint | Location | Remediation |
|---|---|---|
| `collapsible_if` | `hir.rs:316` | Combined the nested `covers(annotation)` and best-module checks into one condition. |
| `too_many_arguments` | `hir.rs:670` | Introduced private `TypeResolutionEnv` to bundle the seven lookup tables; `resolve_type` now takes `name` plus the environment. |
| `needless_lifetimes` | `mobile.rs:1038` | Elided the explicit `'a` on `package_field`; it returns an owned `String`. |
| `mem_replace_with_default` | `nir.rs:4565` | Replaced `std::mem::replace(..., Vec::new())` with `std::mem::take(...)`. |
| `needless_bool` | `nir.rs:5143` | Returned the `statement_returns_on_all_paths` result directly instead of an `if`/`false` pair. |
| `needless_borrow` ×2 | `nir.rs:7580–7581` | Passed the existing `&str` field directly to `inferred_field_type` and `lower_field_get`. |
| `too_many_arguments` | `nir.rs:8603` | Introduced private `EnumVariantTarget` to bundle the resolved enum identity and variant metadata. |
| `too_many_arguments` | `project.rs:130` | Introduced private `LoadState` to bundle the four mutable project-loading accumulators. |
| `format_in_format_args` | `project.rs:382` | Computed `expected_file` once before the diagnostic instead of nesting `format!` inside `format!`. |
| `manual_is_multiple_of` ×2 | `stdlib.rs:1389`, `stdlib.rs:1457` | Used `usize::is_multiple_of(2)` and `is_multiple_of(4)`. |
| `manual_div_ceil` | `stdlib.rs:1432` | Used `usize::div_ceil(3)` for base64 output capacity. |
| `unnecessary_unwrap` | `vm.rs:3446` | Replaced `is_some()` plus `as_ref().unwrap()` with `if let Some(policy) = self.step.as_ref()`. |
| `derivable_impls` | `wasm_backend.rs:210` | Added `Default` to the `WasmFuncType` derive and removed the manual impl. |
| `unnecessary_sort_by` | `wasm_backend.rs:1458` | Replaced comparator with stable `sort_by_key` on the name reference. |

### 2.2 Test targets

| Lint | Location | Remediation |
|---|---|---|
| `needless_borrows_for_generic_args` ×3 | `phase_3_task_api_tests.rs:260,272,282` | Removed the redundant borrow before `format!(...).as_str()` in header assertions. |
| `collapsible_match` ×2 | `nir_validation_tests.rs:348,413` | Combined the outer `find` and inner variant `if let` into one pattern. |
| `err_expect` | `compiler_tests.rs:3273` | Replaced `result.err().expect(...)` with `result.expect_err(...)`. |

No assertion, expected diagnostic code, rendered output, JSON contract or test case was removed or weakened.

### 2.3 Changed-file evidence

Relative to the pre-change backup, C2 touched 10 Rust files (7 source, 3 test):

```text
src/hir.rs          +38 -28    src/mobile.rs       +1 -1    src/nir.rs          +41 -29
src/project.rs      +32 -33    src/stdlib.rs       +3 -3    src/vm.rs           +1 -2
src/wasm_backend.rs +2 -11     tests/compiler_tests.rs +1 -1
tests/nir_validation_tests.rs +4 -8
tests/phase_3_task_api_tests.rs +3 -3
TOTAL: +126 -119, 10 files
```

No CI workflow, lint configuration, `Cargo.toml`, Phase 2/Phase 3 report or example file was modified by C2.

---

## 3. Compatibility assessment

C2 introduces only private helper structs (`TypeResolutionEnv`, `EnumVariantTarget`, `LoadState`) and local expression
changes. There are no public API changes in C2. Behaviour is preserved:

- Module loading order, circular-import detection and diagnostic collection remain identical.
- Enum variant lowering, binding inference and emitted instructions remain identical.
- VM debug stepping still updates the frame span before deciding whether to stop.
- Hex/base64 validation rules, capacities and error messages remain identical.
- `WasmFuncType::default()` still produces empty parameter and result vectors.
- The name-binding sort remains stable and orders by the same string key.

No `#[allow(...)]`, global lint suppression, CI weakening, feature change or behavioural relaxation was introduced.

---

## 4. Verification

All commands were run from `C:\xampp\htdocs\nxl\compiler` after initializing the Visual Studio 2026 x64 environment,
with the explicitly selected `stable-x86_64-pc-windows-msvc` toolchain.

| Check | Command | Exit | Evidence log |
|---|---|---:|---|
| Compile all targets | `cargo +stable-x86_64-pc-windows-msvc check --all-targets` | 0 | `c2_check_final2.log` |
| Clippy gate | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | **0** | `c2_clippy_final2.log` |
| Formatting applied | `cargo +stable-x86_64-pc-windows-msvc fmt --all` | 0 | `c2_fmt_apply.log` |
| Formatting check | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | `c2_fmt_final2.log` |
| Full workspace tests | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | 0 | `c2_full_workspace_final2.log` |
| Targeted tests | `cargo +stable-x86_64-pc-windows-msvc test --test compiler_tests --test module_3_1_a6_tests --test module_3_1_a7_tests --test phase_2_handler_tests --test phase_3_task_api_tests -- --test-threads=1` | 0 | `c2_targeted_tests_final2.log` |

Test counts after formatting:

```text
Full workspace: 52 result blocks, 1,319 passed, 0 failed, 0 ignored, 0 filtered out
Targeted:        5 result blocks,   406 passed, 0 failed, 0 ignored, 0 filtered out
```

Clippy progression during C2:

```text
c2_clippy1.log       5 findings (3 needless_borrows_for_generic_args, 2 collapsible_match)
c2_clippy2.log       1 finding  (err_expect)
c2_clippy3.log       0 findings, exit 0
c2_clippy_final.log  0 findings, exit 0
c2_clippy_final2.log 0 findings, exit 0
```

---

## 5. Stop gate

C2 has cleared every Clippy finding visible to the exact CI gate. C3 has not been started and requires separate explicit
written authorisation. This report does not declare release readiness or owner acceptance.

---

## 6. Git integrity

Post-change read-only checks:

```text
HEAD:              2203d916c4874e8bda020d1e089ee4cbc3a9493c
Branch:            main
Staged changes:    none (git diff --cached --stat empty)
Git mutations:     none
```

Working-tree modifications are limited to the previously accounted-for Phase 2/Phase 3 files, the C1 source/test
changes, the C2 source/test changes and the C0/C1/C2 reports. No commit, stage, push, pull, merge, branch, tag, stash,
reset, checkout replacement or history rewrite was performed.

---

## 7. Evidence locations

- C0 baseline report: `CLIPPY_REMEDIATION_C0_BASELINE_REPORT.md`
- C1 report: `CLIPPY_REMEDIATION_C1_LARGE_ERROR_REPORT.md`
- C2 pre-change backup: `C:\Users\mirro\AppData\Local\Temp\opencode\c2_pre_backup`
- C2 incremental Clippy: `c2_clippy1.log`, `c2_clippy2.log`, `c2_clippy3.log`
- C2 incremental compile checks: `c2_check1.log`, `c2_check2.log`
- C2 final verification: `c2_fmt_final2.log`, `c2_check_final2.log`, `c2_clippy_final2.log`,
  `c2_full_workspace_final2.log`, `c2_targeted_tests_final2.log`
  (first complete pass retained as `c2_fmt_final.log`, `c2_check_final.log`, `c2_clippy_final.log`,
  `c2_full_workspace_final.log`, `c2_targeted_tests_final.log`)

**Stop gate:** C2 complete; stop for owner review. C3 requires separate explicit written authorisation.
