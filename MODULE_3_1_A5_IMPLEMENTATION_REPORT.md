# MODULE 3.1 — A5 IMPLEMENTATION REPORT

Module: 3.1 (A5) — Language Completeness
Source programme: `final_prompt.txt` — PROMPT 06 — A5
Status: IMPLEMENTED AND REGRESSED — STOP for approval before any later module
Date: 2026-11-11
Platform: Windows x64 (Rust 1.99.0 / cargo, Node 24.19.0)

## Summary

Implemented the authorised Module 3.1 scope (**A5**: language completeness) on
top of the accepted Module 3.0 Gate 2, A2, A3 and A4 working trees.

A5 is an *inventory and conformance* module. Its deliverables are:

1. **A systematic inventory** of every construct the parser accepts
   (`specifications/nxl-grammar.ebnf`), compared with its AST representation,
   the HIR/NIR lowering, the runtime, the backends and the documentation.
2. **An accurate classification** of each construct: Implemented, Partially
   implemented, Experimental, Parsed but not lowered, Unsupported or Not
   implemented. Nothing was marked implemented that is not.
3. **Clear diagnostics** for the constructs that are refused.
4. **Specification-to-implementation conformance tests** that lock the
   classification.
5. **One genuine completion** in the generic area, plus the documentation
   fixes the inventory showed.

No construct was implemented only at parser level, and the selected generic
strategy (type erasure with signature instantiation) is unchanged.

## Baseline findings (A5 defects found before implementation)

The inventory was produced by running one small program per construct through
the whole pipeline (`nxl check`, `nxl run`, `nxl build`) under `%TEMP%\a5probe`.
The accepted baseline was: 40 suites green, with the two known
environment-only `ffi_tests` failures (`guest_error_propagates`,
`python_bridge_calls_functions` — `python` is not installed on this host).

Findings:

- **The specification overstated the operators.** §18 claimed that "bitwise
  and shift operators are parsed, lowered and executed on the VM and by the
  JavaScript backend … Bitwise and shift operators work on `Int`". They are
  not implemented at all: `6 & 3` was refused with *"operator is not valid for
  operand types Int and Int"*, which blames the operand types for an operator
  that simply has no semantics.
- **The same applied to `in`, `is` and `..`**, which the grammar defines and
  the specification did not classify at all: `1 in [1, 2]` was refused with an
  operand-type message, and `1 is Int` was refused with *"use of undeclared
  name 'Int'"* — a message about a name, for an operator with no semantics.
- **The specification and the implementation disagreed about shadowing.** The
  spec says blocks create lexical scope; the implementation rejects any
  redeclaration, in the same scope *and* in an enclosing one (`NXL2005`).
  The rule is deliberate and pinned by accepted tests, but it was not stated.
- **A generic function could not pass its own type parameter on** to another
  generic function: `fn outer<T>(v: T) -> T { return inner<T>(v); }` was
  refused with *"type parameter 'T' cannot be used as an explicit type
  argument yet"* — the message of the *construction* limitation, applied to a
  call.
- **A bound on a passed-on parameter could not be proved.** With the call
  above, the callee's `where T: Greeter` had nowhere to be checked.
- **The specification listed no conformance reference**: a reader could not
  tell which constructs were real.

## Implemented changes

`compiler/src/nir.rs`:

- **Clear diagnostics for the operators the grammar defines but the language
  has no semantics for.** `& | ^ << >>`, `in`, `is` and `..` are now refused
  *before* their operands are lowered, with a message that names the operator
  ("operator '&' is not supported yet") instead of blaming the operand types.
  The diagnostic code stays `NXL2001`: the rejection happens during NIR
  lowering, before any backend, and that contract is pinned by the accepted
  regression suite (`bitwise_operators_are_rejected_before_the_backend`).
  An operator that *is* implemented keeps its operand-type diagnostic.
- **A generic function may pass its own type parameter on.** A call
  (`inner<T>(v)`) instantiates the callee with the caller's erased parameter.
  The *construction* path keeps its restriction: an instance still cannot be
  built from the enclosing function's own type parameters (the documented
  Module 2.5 limitation and its accepted test are unchanged).
- **A bound on a passed-on parameter is checked where the parameter is
  bound.** The enclosing function must declare the same `where` bound; if it
  does not, the call is refused with `NXL2014` naming the missing bound and
  a help that shows the declaration to add.

`specifications/language-conformance.md` (new): the construct-by-construct
matrix — AST, lowering, VM, backend, status and evidence for every accepted
construct, plus the deliberate deferrals and how to re-verify the matrix.

`specifications/language-specification.md`: §18 corrected (the operators are
parsed but not lowered; the membership, type-test and range operators are
classified), §19.2 states the redeclaration rule precisely, §22 points at the
conformance matrix.

`docs/04-language-reference.md` and `PRODUCTION_READINESS.md`: the matrix and
the new generic capability recorded; the type-checker, conformance and
diagnostics rows updated.

`compiler/tests/module_3_1_a5_tests.rs` (new): the conformance suite.

## Deliberate deferrals (documented, not half-implemented)

These constructs are in the grammar or the specification and are **not**
implemented. Each is refused with a named diagnostic, and the reason is
recorded in the matrix:

| Construct | Why deferred | Diagnostic |
| --- | --- | --- |
| Bitwise and shift operators | No runtime path; the grammar keeps the spelling for a later semantics decision. | `NXL2001` "operator '&' is not supported yet" |
| `in`, `is`, `..` operators | Same. | `NXL2001` "operator 'in' is not supported yet" |
| Map and set literals | There is no map or set *value* in the NXL runtime; the literal would have no representation. | `NXL2007` |
| Tuple values and tuple/array patterns | A tuple needs a runtime representation, a pattern form and backend support. | `NXL2007` |
| `Option`/`Result` values | The types are recognised; the constructors (`Some`/`None`, `Ok`/`Err`) and their patterns are not designed. | `NXL2007` |
| `null` and `?.` | Nullability is explicit in NEXORA; a null value would contradict `Option<T>`. | `NXL2007` |
| `Char`, `Byte`, `Date`, `Time`, `Duration` | Not designed; `String` carries the text. | `NXL2004` |
| `yield`, `unsafe` | Reserved for coroutines and unchecked blocks; neither has semantics. | `NXL2007` |
| `new` | Classes are constructed by call syntax; `new` would be a second spelling. | `NXL2007` |
| Generic class construction with type arguments | The class constructor path has no type-argument substitution yet. | `NXL2014` |
| Generic closure type arguments | A closure value carries no type parameters at its call site. | `NXL2014` |
| Monomorphisation | The selected strategy is type erasure with signature instantiation (§12.3). | — |

## Regression evidence

- New A5 conformance suite `compiler/tests/module_3_1_a5_tests.rs`:
  **30/30 passed**.
- Preserved suites: Module 3.0 Gate 2 **25/25**, A2 **15/15**, A3 **19/19**,
  A4 **28/28**. `generics_tests` 46, `language_frontend_tests` 129,
  `compiler_tests` 351, `type_system_baseline_tests` 35, `ownership_tests` 48,
  `wasm_backend_tests` 26, `concurrency_tests` 9.
- Full workspace suite: **41 suites green**; the only failing target is
  `ffi_tests` with the two known environment-only failures
  (`guest_error_propagates`, `python_bridge_calls_functions` need `python`) —
  environment-dependent, unrelated to A5, and unchanged from the accepted
  baseline.
- `cargo fmt --all -- --check`: exit 0. `cargo build --bin nxlc`: exit 0.
  `cargo clippy --workspace --all-targets`: exit 0 (pre-existing `cli.rs`
  warnings only; no warning in the files changed for A5).
- Regression coverage across VM and JavaScript: the conformance suite runs a
  representative implemented program on the VM and through the JavaScript
  runtime and compares the output (Node-gated); it also asserts that the
  JavaScript backend refuses the VM-only concurrency constructs with the
  documented diagnostic.

## Preserved state

- No Git staging, committing, pushing or history operations performed. HEAD is
  still `cacef4e58da4246ee0f9cc2aa79bf50b792d8b06` on `main`; no stashes.
- `final_prompt.txt` SHA-256 unchanged (`D61FB5FE…`).
- `compiler/tests/module_3_0_gate2_tests.rs` hash unchanged (`337A515C…`).
- `compiler/src/vm.rs` hash unchanged (`BC015052…`).
- Accepted Module 3.0, A2, A3 and A4 working-tree changes remain in the tree,
  uncommitted. `cargo fmt --all` reformatted
  `compiler/tests/module_3_1_a3_tests.rs` (whitespace only; the suite still
  passes 19/19).
- The A3 generic strategy (type erasure with signature instantiation) and the
  A4 static-check rules are unchanged.

## Known limitations / unresolved risks

- `python` is not installed in the host environment (pre-existing; blocks two
  ffi tests only).
- The conformance matrix is only as complete as the grammar: a construct added
  to the parser without a matrix row is not covered by the suite.
- The matrix describes the *current* implementation, not the specification's
  intent. Where the two disagree, the matrix records the implementation and
  the specification was corrected to match — except for the deferrals listed
  above, which the matrix marks as deferred on purpose.
- A generic call that passes a type parameter on must spell the type argument
  explicitly (`inner<T>(v)`); the inferred spelling cannot carry one and is
  refused with `NXL2014` and a help that points at the explicit form.
- A `for` loop over a value that is not iterable fails at run time
  (`NXL9001`), not at compile time; that is the accepted behaviour pinned by
  `for_in_rejects_non_iterables_loudly`.
- `for-in` over a channel streams until the channel closes, so an unclosed
  channel makes the loop hang — the documented behaviour, not a defect.
- Struct field reads through a reference are still unsupported by the VM
  (`cannot read field 'x' on <ref S>`); pre-existing.

## Next step

MODULE 3.1 (A5) COMPLETE — STOP for approval before starting A6 (Diagnostics
and Error Reporting) or any later item.

## Acceptance

The PROMPT 06 scope is implemented: the syntax is inventoried, each construct
is classified accurately against its AST, lowering, runtime, backends and
documentation, unsupported constructs produce clear diagnostics, the
specification-to-implementation gaps the inventory found are corrected, and
the conformance suite locks the classification.
