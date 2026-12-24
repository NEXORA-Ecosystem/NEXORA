# Programme C2 Phase 1 Completion Report - Executable Conformance Baseline

**Programme:** NEXORA Programme C2 | **Baseline:** `b7cd56f` | **Phase commit:** `9c7f101` | **Tasks:** C2-04-T1, C2-04-T2, C2-04-T5
**Local validation:** complete and green on Windows MSVC | **Cross-platform CI:** PASS (run `51539143940`, attempt 1, all 7 jobs SUCCESS) | **Phase status:** ACCEPTED

---

## 1. Delivered files

| File | Change | Purpose |
| --- | --- | --- |
| `compiler/tests/conformance_tests.rs` | new | Data-driven executable conformance matrix with stable `LC-###` IDs, VM/JS/WASM/native checks, doc-consistency gate and negative self-tests |
| `specifications/language-conformance.md` | updated | Implemented/design split, harness test references, known divergence, permanent ID appendix |
| `specifications/language-specification.md` | updated | Explicit design-only status banner pointing to the implemented matrix |
| `docs/04-language-reference.md` | updated | Explicit implemented-subset status banner; matrix wins on disagreement |
| `specifications/backend-capability-matrix.md` | new | Published, machine-checked per-backend capability table (VM, JavaScript, WebAssembly, Native) |

**No production source file, dependency, lockfile, CI workflow or release file was changed.** Existing `module_3_1_a5_tests.rs` and all other tests remain untouched.

## 2. Matrix contents

44 permanent rows (`LC-###`) spanning all seven major areas (Declarations, Statements, Expressions, Operators, Types, Modules, Backends), with at least one positive and one negative/diagnostic row in every area:

- **28 positive rows:** exact VM output asserted; 27 also executed on the JavaScript backend when Node is available; LC-030 and LC-054 additionally compile to WebAssembly and Native.
- **16 negative/diagnostic rows:** 14 lowering refusals with exact codes (`NXL2001`, `NXL2002`, `NXL2004`, `NXL2005`, `NXL2007`), one VM runtime diagnostic (`NXL9001`, LC-072), and one backend-specific refusal (`NXL2007` on JavaScript and Native for VM-only `std.http`, LC-053).

Backend declarations are data in `compiler/tests/conformance_tests.rs` and published in `specifications/backend-capability-matrix.md`. `the_documented_matrices_match_this_harness` fails if IDs, construct names, areas or backend statuses diverge; four `#[should_panic]` self-tests prove the gate rejects a missing row, a mismatched construct, a missing capability row and a mismatched status.

## 3. Divergence discovered by the baseline

**LC-024 (conditional expression) — JavaScript backend defect, logged for WS-01.** `print(true ? 1 : 2);` prints `1` on the VM, but the JavaScript emitter declares the conditional result variable with `let` inside the `if` branch. The `else` assignment and the later read are therefore out of scope (`ReferenceError`, empty stdout, Node exit 1). Evidence: emitted `build/debug/project.js` from `nxlc build` and `javascript_rows_agree_with_the_vm`. The harness locks this as `diverges` and fails if the behaviour changes (so promotion to `run` or any new breakage is visible). No production source was modified in Phase 1, per phase policy.

No other divergence was found in the matrix rows.

## 4. Local Windows MSVC validation (toolchain `stable-x86_64-pc-windows-msvc`, 1.100.0)

| Gate | Result |
| --- | --- |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo audit --no-fetch` | exit 0 (1673 advisories, 230 crates) |
| `cargo test --test conformance_tests` | 11 passed, 0 failed |
| `cargo build --release` | exit 0 |
| `cargo test --workspace --no-fail-fast` | 54 targets, 1376 passed, 0 failed, 0 ignored |

Transient local flake observed during the retry: `dev_tests::sse_reloads_after_edits_and_reports_recovery` failed once with Windows `WSAETIMEDOUT` (10060) on the SSE read; it passed in isolation (21/21) and in the final full workspace run (1376/1376). This is a pre-existing localhost networking flake, unrelated to Phase 1 files.

An earlier full batch attempt timed out after 90 minutes with the shell killed; individual step reruns completed normally (workspace ~2 minutes). The timeout was a harness/shell issue, not a test hang.

### Cross-platform CI (commit `9c7f10142cb625ffd93fe377a65faf188657f142`)

GitHub Actions run **`51539143940`**, attempt 1, conclusion **`success`**; all 7 jobs succeeded:

| Job | Conclusion |
| --- | --- |
| `build` | success |
| `fmt` | success |
| `test (ubuntu-latest)` | success |
| `test (windows-latest)` | success |
| `test (macos-latest)` | success |
| `clippy` | success |
| `dependency-audit` | success |

Run URL: `https://github.com/NEXORA-Ecosystem/NEXORA/actions/runs/51539143940`

## 5. Acceptance criteria status (proposal §9)

| # | Criterion | Status |
| --- | --- | --- |
| 1 | Reconciled spec with implemented/design split and test reference per implemented row | PASS |
| 2 | `conformance_tests.rs` executes every row; a missing row fails | PASS (including four negative gate self-tests) |
| 3 | Backend capability matrix is data-driven and published Markdown matches | PASS |
| 4 | Positive, negative and diagnostic rows in every major area | PASS (enforced by `every_language_area_has_positive_and_negative_rows`) |
| 5 | Workspace green: 0 failed; fmt/clippy/audit/release exit 0 | PASS locally on Windows MSVC, and across all CI jobs |
| 6 | CI green on Ubuntu, Windows and macOS for the pushed commit | PASS (run `51539143940`, attempt 1, 7/7 SUCCESS) |
| 7 | No production source file changed | PASS |

## 6. Phase boundary

Phase 1 is accepted: all seven acceptance criteria pass, with cross-platform CI green on `9c7f101`. Later C2 phases and the WS-01 fix for LC-024 are not part of this phase and remain unauthorised. Untracked Programme C2 initiation reports from the initiation assessment are preserved in the working tree.
