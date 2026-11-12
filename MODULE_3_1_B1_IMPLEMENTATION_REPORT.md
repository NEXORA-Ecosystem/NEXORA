# MODULE 3.1 — B1 IMPLEMENTATION REPORT

Module: 3.1 (B1) — NIR Architecture and Completeness
Source programme: `final_prompt.txt` — PROMPT 09 — B1
Status: IMPLEMENTED AND REGRESSED — STOP for approval before any later module
Date: 2026-11-12
Platform: Windows x64 (Rust 1.99.0 / cargo, Node 24.19.0)

## Summary

Implemented the authorised **B1 — NIR Architecture and Completeness** on top of
the accepted Module 3.0 Gate 2 and A2–A6 working trees, with the HTTP Phase 0
audit informing the design rather than interrupting it.

B1 is an *architecture* module: the NIR is the contract between the compiler
front end and the back ends, and the deliverable is that this contract is
complete, enforced and able to carry the capabilities the programme has
deferred.

Delivered:

1. **Every instruction is understood by the verifier — enforced by the
   compiler.** The verifier's four views of an instruction are now exhaustive
   matches. Adding an instruction to the IR fails the build until the
   verifier says what it defines, uses and guarantees. Before B1 the four
   helpers ended in `_ => …`, so a new instruction could be emitted by a
   compiler pass and silently ignored.
2. **Nested regions are part of the IR.** The verifier now flattens `If`,
   `Loop` and `Try` regions into the enclosing block's execution order, so the
   instructions inside a branch or a loop are verified instead of being
   invisible.
3. **New contract checks**: a call must name a function the module knows; a
   loop's condition must be produced by the loop; a parameter's type must
   match its function signature; an await requires a task value.
4. **The verified-IR contract is documented**, including how the deferred
   language capabilities (collections, maps, JSON, HTTP, database) fit into
   the IR **without being implemented**.
5. **Negative tests with deliberately malformed IR** (17 tests).

No language capability was added, and no language semantics were changed:
the generic strategy, the static-check rules and the diagnostic contract of
A2–A6 are untouched.

## Baseline findings (B1 defects found before implementation)

The audit measured the IR against the PROMPT 09 scope, by comparing the
`Instruction` enum with the verifier's four views:

| View | Before B1 |
| --- | --- |
| `instruction_results` | 36 of 52 variants named; 16 fell through `_ => Vec::new()` |
| `instruction_value_types` | 36 of 52 named; 16 fell through |
| `instruction_operands` | 39 of 52 named; 13 fell through |
| `verify_instruction_types` | 44 of 52 named; 8 fell through |

Specific defects:

- **No exhaustiveness guarantee.** A new instruction variant would compile and
  be silently unverified — the opposite of "every instruction emitted by a
  compiler pass must be understood by the verifier".
- **Nested regions were not part of the IR for the verifier.** `Try` regions
  were flattened; `If` and `Loop` regions were not, so the instructions inside
  a branch or a loop body were never verified.
- **A call to a function that does not exist passed verification.** The
  verifier checked a call against a signature *when it found one*, and said
  nothing when it did not — so a malformed cross-function reference was
  accepted.
- **A loop's condition was not checked** against the loop that owns it.
- **A parameter's declared type was not checked** against the function
  signature it belongs to.
- **An await did not check** that it awaits a task.
- The IR design specification described the *design* of NIR but not the
  contract the verifier holds, and said nothing about how the deferred
  capabilities (collections, maps, JSON, HTTP, database) would fit.

## Implemented changes

`compiler/src/nir.rs`:

- `instruction_results`, `instruction_value_types` and `instruction_operands`
  are exhaustive: every one of the 52 instruction variants is named, with the
  variants that define no value and use no operand stated explicitly. The
  compiler now rejects an instruction the verifier has not learned about.
- `verify_instruction_types` is exhaustive, and gained the contract checks
  that were missing: the parameter type against the function signature, the
  awaited value against the task requirement, and the loop condition against
  the loop that must produce it.
- `push_flattened` now descends into `If`, `Loop` and `Try` regions, so the
  values those regions define and use are verified. A loop's condition is the
  one exception: it is produced *inside* the loop, so it is checked against
  the loop's own condition instructions rather than treated as an enclosing
  use.
- A call must name something the module can call: a declared function or
  method, a foreign ABI entry, a standard-library builtin, or one of the
  compiler's own builtins. A call to nothing else is malformed NIR.

`specifications/nir-design.md`:

- New §12 "The verified IR contract": the exhaustiveness guarantee, the
  nested-region rule, what the verifier checks, the dynamic boundary, and
  §12.5 "How later language capabilities fit" — the fixed extension points
  for collections, maps, JSON, HTTP and database values, with the rule that a
  capability needing a *new value kind* must add it to the type model and the
  verifier together, never as an untyped hole.

`compiler/tests/nir_validation_tests.rs` (new): 17 tests — the emitted
program verifies, nested-region values are verified, and malformed IR is
rejected with a diagnostic that names the defect.

`compiler/tests/compiler_tests.rs`: one accepted hand-built IR test now
declares the function it calls, because a call must name a known function.

## Deliberately not done

- **A method the receiver's type does not declare is still a catchable
  runtime error**, not a static one. NXL defines it that way, and an earlier
  B1 attempt to reject it statically broke the accepted behaviour
  (`unknown_method_is_catchable`). The boundary is now documented in the NIR
  design instead of changed.
- **No language capability was implemented.** The audit's list (collections,
  maps, JSON, NXL request/response types, NXL-visible database access) is the
  next stage's work, and the IR is now ready to carry it.

## Regression evidence

- New B1 suite `compiler/tests/nir_validation_tests.rs`: **17/17 passed**.
- Preserved suites: Module 3.0 Gate 2 **25/25**, A2 **15/15**, A3 **19/19**,
  A4 **28/28**, A5 **30/30**, A6 **17/17**. `generics_tests` 46,
  `language_frontend_tests` 129, `compiler_tests` 351, `ownership_tests` 48,
  `wasm_backend_tests` 26.
- Full workspace suite: **44 suites green**; the only failing target is
  `ffi_tests` with the two known environment-only failures
  (`guest_error_propagates`, `python_bridge_calls_functions` need `python`) —
  environment-dependent, unrelated to B1, and unchanged from the accepted
  baseline.
- Two suites (`http_tests`, `nls_tests`) are **flaky under the parallel
  workspace run** — they bind ports and can lose a race. Both pass in
  isolation (16/16 and 20/20) and both have failed intermittently in full
  runs before B1. They are not caused by B1 and are recorded here as an
  observed flake, not as a pass.
- `cargo fmt --all -- --check`: exit 0. `cargo build --bin nxlc`: exit 0.
  `cargo clippy --workspace --all-targets`: exit 0 (the pre-existing
  `result_large_err` warnings on `CliError` remain — see §5).

## Preserved state

- No Git staging, committing, pushing or history operations performed. HEAD is
  still `cacef4e58da4246ee0f9cc2aa79bf50b792d8b06` on `main`; no stashes.
- `final_prompt.txt` SHA-256 unchanged (`D61FB5FE…`).
- `compiler/tests/module_3_0_gate2_tests.rs` hash unchanged (`337A515C…`).
- `compiler/src/vm.rs` hash unchanged (`BC015052…`).
- Accepted Module 3.0 and A2–A6 working-tree changes remain in the tree,
  uncommitted.
- The A3 generic strategy, the A4 static-check rules and the A6 diagnostic
  contract are unchanged; B1 touched the verifier and the IR design only.

## Known limitations / unresolved risks

- `python` is not installed on the host environment (pre-existing; blocks two
  ffi tests only).
- The `http_tests` and `nls_tests` port race described above.
- The verifier's dominance analysis uses a flattened order, so a value defined
  in one branch of a conditional and used in the other is reported by index
  order rather than by true dominance. The compiler never produces such code;
  the approximation only affects hand-built IR.
- The IR carries no ownership or borrow metadata beyond the reference type
  itself. The NIR design lists ownership state, borrow validity and lifetime
  boundaries as *should* carry metadata; implementing them is a language-level
  change and is not part of B1.
- The CI clippy gate (`-D warnings`) remains red on the pre-existing
  `result_large_err` warnings. This is registered as a production-readiness
  defect (from the HTTP Phase 0 audit) and is **not** addressed here: the
  instruction was to investigate the safest representation change and assess
  its impact before modifying anything, and that investigation is a separate
  piece of work.

## Next step

B1 COMPLETE — STOP for approval. B2 (Compiler Pipeline Completion) and every
later module remain unauthorised.

## Acceptance

The PROMPT 09 scope is implemented: the IR has a stable type representation,
complete instruction definitions, operand, result, definition/use, control
flow, branch target, dominance, reachability, metadata, debug span,
cross-function, module reference, foreign ABI, loop metadata, aggregate and
dispatch validation; every emitted instruction is understood by the verifier
*by construction*; and the malformed-IR regressions are in place.
