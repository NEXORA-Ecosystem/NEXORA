# Programme B — Phase 2 Clippy Baseline Comparison Report

**Status:** EVIDENCE RECORD — Phase 2 subsequently **ACCEPTED WITH DOCUMENTED EXCEPTIONS**  
**Prepared:** 2026-11-28  
**Owner-requested question:** do the 294 remaining Clippy errors genuinely pre-date the Phase 2 changes?  
**Answer from this evidence:** **Yes.** The pre-Phase-2 parent and the current post-remediation tree produce the same 294-finding multiset by file and lint; zero findings are unique to the current tree.

This report establishes a factual baseline. The owner subsequently accepted Phase 2 with documented exceptions in `PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md`. This report itself does **not** declare CI green, certify production readiness, or authorise Phase 3.

---

## 1. Scope and protection

- The comparison was read-only with respect to the repository.
- Repository HEAD remains `2203d916c4874e8bda020d1e089ee4cbc3a9493c`.
- No commit, stage, tag, push, pull, merge, branch, reset, rebase, or other Git mutation was performed.
- Authorised working-tree changes remain uncommitted.
- The parent tree was extracted to a temporary directory outside the repository:
  `C:\Users\mirro\AppData\Local\Temp\opencode\p2_baseline_src`.
- No repository source, test, or configuration file was modified by this comparison.

## 2. Evidence artefacts

All artefacts below are in `C:\Users\mirro\AppData\Local\Temp\opencode` and are not part of the repository tree.

| Artefact | Purpose | SHA-256 |
|---|---|---|
| `p2_baseline.tar` | Archive of parent commit `2a7f65b29dc0e3367a7bbe107beebea0997a25e8` | `7F858F14BCBE4FC75E407B01FA969E3FC1A2869D8FEB3AD04A1E74626948E2A3` |
| `baseline_clippy.log` | Same Clippy gate run against the extracted parent tree | `77CDA680531A9527A4EDC4FAE44D080CC330FE7574C63BA950D2533AC6554E5B` |
| `remediation_clippy.log` | Authoritative post-remediation Clippy log for current tree | `955896382087382EC5A06DA3A9CF4AC90879DF2101A98DCCA4197B129E5C2EDC` |
| `clippy_compare.py` | Parser/comparison script used below | `D7AD429E001FD6A62A7657DF872D10CC41D20A80269772CAFD5F11D761A6DE30` |

## 3. Commands and results

### 3.1 Parent extraction

```text
git -c safe.directory=C:/xampp/htdocs/nxl archive -o C:\Users\mirro\AppData\Local\Temp\opencode\p2_baseline.tar 2a7f65b29dc0e3367a7bbe107beebea0997a25e8
tar -xf C:\Users\mirro\AppData\Local\Temp\opencode\p2_baseline.tar -C C:\Users\mirro\AppData\Local\Temp\opencode\p2_baseline_src
```

Both commands exited **0**. The extracted tree contained `compiler/Cargo.toml`, `compiler/src/vm.rs`, and `compiler/src/web.rs`. `compiler/src/handler.rs` was absent, consistent with the Phase 2 addition.

### 3.2 Identical Clippy gate

Run against the extracted parent tree:

```text
call "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
set "PATH=C:\Users\mirro\.cargo\bin;%PATH%"
cd /d C:\Users\mirro\AppData\Local\Temp\opencode\p2_baseline_src\compiler
cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings
```

Exit: **101**.

The log ends with:

```text
error: could not compile `nxl-compiler` (lib) due to 294 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `nxl-compiler` (lib test) due to 294 previous errors
```

The current-tree log in `remediation_clippy.log` was produced by the same command from `C:\xampp\htdocs\nxl\compiler` and also exited **101**.

### 3.3 Toolchain

```text
cargo 1.100.0 (3acc79c0c 2026-11-05)
rustc 1.100.0 (0ef1bc386 2026-11-09)
clippy 0.1.100 (0ef1bc3860 2026-11-09)
```

Host setup used `vcvars64.bat`; the GNU `dlltool`/assembler path was not used.

### 3.4 Comparison method

`clippy_compare.py` removes ANSI escapes, reads each log as UTF-8/UTF-16, and extracts each `error:` diagnostic followed by its `--> src...` location. Findings are grouped by:

- file path, and
- exact Clippy lint message.

Exact line numbers are deliberately **not** compared: Phase 2 added and reformatted source lines, so line numbers are expected to shift. The comparison asks whether any current file/lint pair is absent from the pre-Phase-2 parent.

## 4. Results

### 4.1 Overall

| Measure | Parent `2a7f65b` | Current post-remediation | Difference |
|---|---:|---:|---:|
| Total Clippy findings | **294** | **294** | **0** |
| File/lint pairs unique to current | — | — | **0** |
| File/lint pairs unique to parent | — | — | **0** |

### 4.2 By lint

| Clippy lint message | Parent | Current |
|---|---:|---:|
| `Err`-variant returned from this function is very large (`result_large_err`) | 271 | 271 |
| `Err`-variant returned from this closure is very large (`result_large_err`) | 7 | 7 |
| function has too many arguments (`too_many_arguments`) | 3 | 3 |
| expression creates a reference immediately dereferenced (`needless_borrow`) | 2 | 2 |
| manual implementation of `.is_multiple_of()` | 2 | 2 |
| `collapsible_if` | 1 | 1 |
| `needless_lifetimes` | 1 | 1 |
| `mem_replace_with_default` | 1 | 1 |
| `needless_bool` | 1 | 1 |
| `format_in_format_args` | 1 | 1 |
| `manual_div_ceil` | 1 | 1 |
| `unnecessary_unwrap` | 1 | 1 |
| `derivable_impls` | 1 | 1 |
| `unnecessary_sort_by` | 1 | 1 |
| **Total** | **294** | **294** |

### 4.3 By file

| File | Parent | Current |
|---|---:|---:|
| `src\nir.rs` | 59 | 59 |
| `src\parser.rs` | 56 | 56 |
| `src\cli.rs` | 54 | 54 |
| `src\wasm_backend.rs` | 36 | 36 |
| `src\mobile.rs` | 23 | 23 |
| `src\backend.rs` | 19 | 19 |
| `src\project.rs` | 11 | 11 |
| `src\vm.rs` | 10 | 10 |
| `src\lexer.rs` | 6 | 6 |
| `src\runtime.rs` | 6 | 6 |
| `src\hir.rs` | 4 | 4 |
| `src\devserver.rs` | 3 | 3 |
| `src\stdlib.rs` | 3 | 3 |
| `src\lib.rs` | 2 | 2 |
| `src\debugger.rs` | 1 | 1 |
| `src\dev.rs` | 1 | 1 |
| **Total** | **294** | **294** |

### 4.4 Phase 2-specific findings

- The pre-remediation verification log recorded **296** errors, including the two Phase 2 findings at `src/handler.rs:232:47` and `src\vm.rs:3823:6`.
- After the minimal `Box<Diagnostic>` correction, the current log records **294** errors.
- The parent baseline also records **294** errors.
- Neither log contains a finding in `handler.rs`; the parent file does not exist, and the current file has zero findings.
- Neither log contains a finding at `src\vm.rs:3823:6` or naming `execute_handler`.

## 5. Conclusion

The submitted classification is independently confirmed by this read-only comparison:

1. The **294** current Clippy findings were already present in the pre-Phase-2 parent tree.
2. No current finding introduces a new file/lint pair.
3. The two Phase 2-specific findings were real, were fixed, and account for the 296-to-294 drop.
4. The remaining backlog is therefore not introduced by the Phase 2 changes or the Phase 2 remediation.

This factual confirmation supported the owner's subsequent decision to accept the backlog as a documented, non-blocking Phase 2 exception. The CI Clippy gate remains **red** under `-D warnings` and must not be represented as green. Production Release 1.0 readiness remains unapproved, and Phase 3 remains blocked until separate written authorisation.

## 6. Repository state after evidence collection

```text
HEAD: 2203d916c4874e8bda020d1e089ee4cbc3a9493c
git status --short:
 M PRODUCTION_READINESS.md
 M compiler/src/handler.rs
 M compiler/src/lib.rs
 M compiler/src/vm.rs
 M compiler/src/web.rs
 M compiler/tests/phase_2_handler_tests.rs
?? PROGRAMME_B_PHASE_2_CLOSEOUT_REPORT.md
?? PROGRAMME_B_PHASE_2_FORMAL_ACCEPTANCE_CHECKLIST.md
?? PROGRAMME_B_PHASE_2_QUALITY_REMEDIATION_REPORT.md
?? PROGRAMME_B_PHASE_2_VERIFICATION_REPORT.md
?? PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md

git diff --cached --stat: (empty)
```

This report is an additional untracked documentation artefact; no Git mutation occurred.
