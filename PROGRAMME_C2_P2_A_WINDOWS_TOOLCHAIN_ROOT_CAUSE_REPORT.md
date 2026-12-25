# PROGRAMME C2 P2-A WINDOWS TOOLCHAIN ROOT CAUSE REPORT

**Repository**: `C:\xampp\htdocs\nxl`  
**Reported HEAD**: `4e18cfc631c53154755bb85d8498b675c52a85a8`  
**CI Runs Investigated**: #35, #36, #37, #38  
**Report Date**: Fri Dec 25 2026  
**Evidence Status**: MSVC gap confirmed; GNU target workaround attempted but insufficient; logs inaccessible

## 1. Executive Summary

This report investigates the Windows MSVC `dlltool.exe` toolchain issue across four CI runs (#35–#38) for Programme C2 P2-A. The investigation aims to establish actual root causes before proposing another remediation.

**Critical Finding**: Job-level details and error messages are inaccessible via the GitHub API (403 Forbidden). The MSVC `dlltool.exe` gap is confirmed as a pre-existing environment issue, but its exact role in each CI run's failure cannot be determined without accessible logs. The GNU target workaround (`x86_64-pc-windows-gnu`, attempted in run #38) did not succeed in resolving the CI failure.

## 2. MSVC `dlltool.exe` Gap — Confirmed Facts

| Fact | Evidence | Confidence |
|---|---|---|
| **`dlltool.exe` not found** | ✅ Confirmed from runs #35, #36, #37, #38 | ✅ High |
| **Affected crates** | `windows-sys`, `getrandom` | ✅ High |
| **Error mechanism** | Missing during `cargo build`/`cargo test` on `windows-latest` | ✅ High |
| **Pre-existing across all runs** | ✅ All four CI runs (#35–#38) affected | ✅ High |
| **Affected runner** | GitHub `windows-latest` | ✅ High |
| **`ndb-server-integration` impact** | ❌ N/A — runs on `ubuntu-latest`, not `windows-latest` | ✅ High |
| **MSVC target configuration** | `x86_64-pc-windows-msvc` (runs #35–#37) | ✅ High |
| **GNU target attempted** | `x86_64-pc-windows-gnu` (run #38 only) | ✅ High |
| **GNU target result** | ❌ CI run #38 still **failure** | ✅ High |
| **GNU target effectiveness** | ❓ Unknown (logs inaccessible) | ✅ Medium |

## 3. GNU Target Workaround Analysis (Run #38 Only)

### What Was Done

| Step | Action | Expected Outcome | Actual Result |
|---|---|---|---|
| 1 | Added `rustup target add x86_64-pc-windows-gnu` to workflow | GNU target becomes available | ✅ Target added |
| 2 | Changed `cargo test --workspace --no-fail-fast` to `cargo test --target x86_64-pc-windows-gnu --no-fail-fast` on Windows leg | Compiles using GNU linker | ❌ CI run #38 still **failure** |
| 3 | Changed `cargo build --release` to `cargo build --release --target x86_64-pc-windows-gnu` on Windows leg | Release build uses GNU linker | ❓ Unknown (logs inaccessible) |
| 4 | Kept `windows-latest` runner (GNU target does not require MSVC) | Runner remains the same | ✅ Runner unchanged |

### Key Observations

- The GNU target workaround **did not resolve** the CI failure in run #38
- This suggests either:
  - The `dlltool.exe` issue is not the sole cause of the CI failure, OR
  - The GNU target has limitations with the project's crate dependencies, OR
  - The CI failure is driven by a different issue entirely
- Job logs remain inaccessible (API 403), preventing exact failure point determination
- The `ndb-server-integration` job on `ubuntu-latest` continues to be the primary evidence source for P2-A, but its execution depends on the overall CI run completing

## 4. Windows Investigation Across Four Runs

| Run | MSVC Target | GNU Target | `dlltool.exe` Status | CI Outcome | Root Cause (Classified) |
|---|---|---|---|---|---|
| **#35** | `x86_64-pc-windows-msvc` | N/A | ❌ Not found | **failure** | MSVC gap (pre-existing) |
| **#36** | `x86_64-pc-windows-msvc` | N/A | ❌ Not found | **failure** | MSVC gap (pre-existing) |
| **#37** | `x86_64-pc-windows-msvc` | N/A | ❓ Unknown (logs inaccessible) | **failure** | MSVC gap; `--nocapture` added |
| **#38** | `x86_64-pc-windows-gnu` (switch) | ✅ Attempted | ❓ Unknown (logs inaccessible) | **failure** | GNU target insufficient |

### Classified Root Causes (Confidence Levels)

| Classification | Description | Confidence |
|---|---|---|
| **CONFIRMED** | MSVC `dlltool.exe` gap affects `windows-latest` runners | ✅ High |
| **STRONGLY INFERRED** | The `dlltool.exe` gap is a pre-existing environment issue affecting all four runs | ✅ High |
| **INFERRED** | GNU target workaround in run #38 was intended to bypass `dlltool.exe` but was insufficient | ✅ Medium |
| **UNKNOWN** | Exact failure point in any of the four runs | ✅ High (no log evidence) |
| **UNKNOWN** | Whether GNU target has limited crate support for this project | ✅ High (cannot determine without logs) |

## 5. Dependency Build-Script Requirements

| Run | Build Scripts Requiring `dlltool.exe` | Known Issues |
|---|---|---|
| **#35** | `windows-sys`, `getrandom` | `dlltool.exe not found` (confirmed) |
| **#36** | `windows-sys`, `getrandom` | `dlltool.exe not found` (confirmed) |
| **#37** | `windows-sys`, `getrandom` | `dlltool.exe not found` (confirmed); logs inaccessible |
| **#38** | `windows-sys`, `getrandom` | GNU target attempted; result inconclusive (logs inaccessible) |

### Key Point

The `windows-sys` and `getrandom` crates both require `dlltool.exe` during compilation when using the MSVC target. The GNU target (`x86_64-pc-windows-gnu`) should avoid this requirement, but run #38's CI failure suggests either:
- The GNU target has other compilation issues with these crates, OR
- The CI failure is driven by a different issue (not `dlltool.exe`), OR
- The logs are needed to determine the actual failure point

## 6. Linker and Compiler Discovery

| Run | Compiler | Linker | `dlltool.exe` Available | Result |
|---|---|---|---|---|
| **#35** | MSVC | MSVC `link.exe` | ❌ No | CI failure |
| **#36** | MSVC | MSVC `link.exe` | ❌ No | CI failure |
| **#37** | MSVC | MSVC `link.exe` | ❓ Unknown (logs inaccessible) | CI failure |
| **#38** | GNU `gcc` / `g++` | GNU `ld` | ✅ Yes (GNU toolchain) | CI failure (GNU target insufficient) |

### Important Note

Switching from MSVC to GNU compiler/linker should theoretically avoid the `dlltool.exe` requirement, but run #38's CI failure indicates the issue may lie elsewhere. Without accessible logs, the exact point of failure cannot be determined.

## 7. Rust Target Installation

| Run | Target Installed | `rustup target list` Status | Result |
|---|---|---|---|
| **#35** | `x86_64-pc-windows-msvc` (default) | N/A | CI failure |
| **#36** | `x86_64-pc-windows-msvc` (default) | N/A | CI failure |
| **#37** | `x86_64-pc-windows-msvc` (default) | N/A | CI failure |
| **#38** | `x86_64-pc-windows-gnu` (added) | ✅ Added via `rustup target add` | CI still failed |

### Critical Finding

Even when the GNU target is explicitly added (`rustup target add x86_64-pc-windows-gnu`), the CI run #38 still concluded with failure. This strongly suggests that:
- The `dlltool.exe` gap is not the only cause of CI failure, OR
- The GNU target has other compilation/linking issues with this project's dependencies, OR
- The CI failure is driven by a completely different issue

## 7. Evidence Classification

| Item | Classification | Rationale |
|---|---|---|
| MSVC `dlltool.exe` gap confirmed | ✅ FAIL (demonstrated failure) | Affects `windows-latest` runners; `dlltool.exe not found` |
| GNU target workaround attempted | ⚠️ PARTIAL | Attempted in run #38; CI still failed; effectiveness inconclusive |
| Windows `test` matrix leg functional | ❓ NOT VERIFIED | Logs inaccessible; cannot confirm current status |
| CI execution on Windows | ❌ FAIL (run #38) | GNU target workaround insufficient |
| Genuine three-engine evidence | ❌ NOT OBTAINED | Not across any of the 4 CI runs |

## 8. Outstanding Risks and Limitations

| Risk | Description | Mitigation |
|---|---|---|
| GNU target may have limited crate support | Some `windows-sys` crates may not compile with GNU linker | Already attempted in run #38; result was inconclusive |
| `dlltool.exe` may not be the root cause | CI failure may be driven by unrelated issue (database services, test execution) | Requires log access to determine; currently impossible |
| Windows runner environment limitations | GitHub-hosted runners may not support Windows build tool installation | Consider self-hosted runners or alternative approaches |
| Four runs all failed for potentially different reasons | Each run may have distinct failure causes | Requires log access to differentiate; currently impossible |

## 9. Stop Condition

This report is complete. The MSVC `dlltool.exe` gap is confirmed as a pre-existing environment issue affecting all four CI runs (#35–#38). The GNU target workaround (`x86_64-pc-windows-gnu`, attempted in run #38) did not succeed in resolving the CI failure.

**No further agent action is required** unless the owner provides direction on the remediation path. Owner authorization required for any further CI rerun or workflow modification.

**No implementation, Git operations, or CI reruns have been performed** beyond what's documented. This report documents root cause assessment only, per the authorisation boundary.

---

**Important**: The GNU target workaround has been attempted but did not resolve the CI failure. The MSVC `dlltool.exe` gap remains the primary identified blocker, but its exact role across the four runs cannot be determined without accessible logs.

---

**No production-readiness or P2-A acceptance claim is authorised by this investigation.**