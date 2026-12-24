# NEXORA Backend Capability Matrix

Programme C2 Phase 1. Status values:

| Value | Meaning |
| --- | --- |
| `run` | Compiled and executed by the conformance harness (`compiler/tests/conformance_tests.rs`). |
| `compile` | Compiled by the harness; execution is covered by that backend's own test suite. |
| `refused` | The backend must reject the row with the exact documented `NXL####` diagnostic. |
| `diverges` | Runs, but is known to disagree with the VM. Locked by the harness with evidence; fixing it is a runtime-workstream task. |
| `n/a` | Not declared for that backend yet. |

The VM is the authoritative runtime and executes every row. A row is added to a backend only with evidence; `n/a` is an honest declaration, not a failure.

JavaScript execution rows require Node: `javascript_rows_agree_with_the_vm`
skips them only when `Runtime::node_available()` is false (matching the
existing frontend parity tests). That skip is environment-dependent; CI
provides Node on all three platforms.

`compiler/tests/conformance_tests.rs::the_documented_matrices_match_this_harness`
fails if this table and the harness data diverge.

| ID | Construct | VM | JavaScript | WebAssembly | Native |
| --- | --- | --- | --- | --- | --- |
| LC-001 | let binding | run | run | n/a | n/a |
| LC-002 | function declaration | run | run | n/a | n/a |
| LC-003 | struct declaration and field access | run | run | n/a | n/a |
| LC-004 | enum declaration and match | run | run | n/a | n/a |
| LC-005 | class with methods | run | run | n/a | n/a |
| LC-006 | impl block | run | run | n/a | n/a |
| LC-010 | if / else | run | run | n/a | n/a |
| LC-011 | while loop | run | run | n/a | n/a |
| LC-012 | for over an array | run | run | n/a | n/a |
| LC-013 | for over an integer range | run | run | n/a | n/a |
| LC-014 | break and continue | run | run | n/a | n/a |
| LC-015 | try / catch | run | run | n/a | n/a |
| LC-016 | match with a binding pattern | run | run | n/a | n/a |
| LC-020 | scalar literals | run | run | n/a | n/a |
| LC-022 | array literal and index read | run | run | n/a | n/a |
| LC-023 | map literal | run | run | n/a | n/a |
| LC-024 | conditional expression | run | diverges | n/a | n/a |
| LC-025 | closure literal | run | run | n/a | n/a |
| LC-030 | arithmetic precedence | run | run | compile | compile |
| LC-031 | comparison operators | run | run | n/a | n/a |
| LC-032 | boolean operators | run | run | n/a | n/a |
| LC-033 | string concatenation | run | run | n/a | n/a |
| LC-034 | compound assignment | run | run | n/a | n/a |
| LC-040 | annotated scalar types | run | run | n/a | n/a |
| LC-041 | array type annotation | run | run | n/a | n/a |
| LC-050 | std.math | run | run | n/a | n/a |
| LC-051 | std.strings | run | run | n/a | n/a |
| LC-042 | unknown type Char | run | n/a | n/a | n/a |
| LC-052 | unknown stdlib function | run | n/a | n/a | n/a |
| LC-053 | VM-only std.http rejected by JS and native backends | run | refused | n/a | refused |
| LC-054 | cross-backend scalar arithmetic | run | run | compile | compile |
| LC-072 | division by zero | run | n/a | n/a | n/a |
| LC-060 | match expression | run | n/a | n/a | n/a |
| LC-061 | tuple literal | run | n/a | n/a | n/a |
| LC-062 | bitwise and | run | n/a | n/a | n/a |
| LC-063 | in operator | run | n/a | n/a | n/a |
| LC-064 | character literal | run | n/a | n/a | n/a |
| LC-065 | null literal | run | n/a | n/a | n/a |
| LC-066 | yield | run | n/a | n/a | n/a |
| LC-067 | unsafe block | run | n/a | n/a | n/a |
| LC-068 | safe navigation operator | run | n/a | n/a | n/a |
| LC-069 | new expression | run | n/a | n/a | n/a |
| LC-070 | set literal | run | n/a | n/a | n/a |
| LC-071 | redeclaration in the same scope | run | n/a | n/a | n/a |

Note on refusal rows: the VM column reads `run` because the VM is the reference pipeline; the harness asserts that these rows are refused during lowering with the documented diagnostic, before any backend runs. Refusal rows are not declared for JavaScript, WebAssembly or Native.

Known divergences: LC-024 emits the conditional result variable with `let` inside the `if` branch in the JavaScript backend, so the `else` assignment and the later read are out of scope (`ReferenceError`, empty stdout) while the VM prints `1`. The harness locks this behaviour and fails if it changes; the fix belongs to WS-01.

Backend refusals: LC-053 lowers for the VM but is refused with `NXL2007` by the JavaScript and Native backends; `backend_refusal_rows_match_documented_diagnostics` asserts both codes.
