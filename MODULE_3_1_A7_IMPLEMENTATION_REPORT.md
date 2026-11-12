# MODULE 3.1 — A7 IMPLEMENTATION REPORT

Module: 3.1 (A7) — Language Specification Conformance
Source programme: `final_prompt.txt` — PROMPT 08 — A7
Status: IMPLEMENTED AND REGRESSED — STOP for approval before any later module
Date: 2026-11-11
Platform: Windows x64 (Rust 1.99.0 / cargo, Node 24.19.0)

## Summary

Implemented the authorised Module 3.1 scope (**A7**: language specification
conformance) on top of the accepted Module 3.0 Gate 2 and A2–A6 working trees.

A7 is the final module of the A-series. It was carried out as a
**reconciliation first** exercise, as the programme requires: the language
specification, the grammar and the compiler were compared construct by
construct, the deviations were listed, and only then was anything changed.

Delivered:

1. **The grammar now describes the language the compiler accepts.** It had
   fallen behind the parser: it did not describe `impl` type lists, `export`,
   `extern` blocks, `?.`, `new`, `borrow mut`/`ref mut`, qualified object
   literals or reference type annotations.
2. **Every example in the language specification compiles.** Several were not
   valid NEXORA; they are corrected, and the fragments are marked so a
   conformance suite can tell a fragment from a broken example.
3. **The specification's claims were checked against the compiler**, and the
   two places where it was silent or wrong were corrected.
4. **One runtime divergence between the VM and the JavaScript backend was
   found and fixed**: a closure that captured a value returned the wrong
   result in JavaScript.
5. **One classification error in the A5 conformance matrix was corrected**:
   the `match` *expression* form is parsed but never lowered.
6. **An automated conformance suite** (`compiler/tests/module_3_1_a7_tests.rs`)
   that holds the specification, the grammar, the compiler and the backends
   together.

## Baseline findings (A7 deviations found before implementation)

The audit ran three mechanical sweeps over the artefacts: every `nxl` block in
the specification was compiled, every form the grammar describes was compiled,
and every semantic claim in the specification was executed on the VM and on
the JavaScript backend.

**Specification deviations**

- §11.3's trait and interface example omitted the `;` after a method
  signature: it was not a valid program (`NXL1001`).
- §12's `where T: Greeter` example used a trait it never declared
  (`NXL2014`).
- §12.1's generic-method example implemented the same trait twice for one
  type: the second implementation is a duplicate method (`NXL2005`).
- §16's collections example presented map and set literals as working code;
  they are refused with `NXL2007`.
- §19.4's `Option` example was an uninitialised binding, which is refused
  (`NXL2007`).
- §9 did not say that the `match` **expression** form is parsed but not
  lowered — only the statement form lowers.
- §11.2 did not mention that the `new` expression is parsed but not lowered.
- §3.1 lists `use` as a reserved word without saying that it carries no
  syntax.

**Grammar deviations** — the grammar did not describe: `impl` type lists,
`export`, `extern` blocks, `?.`, `new`, `borrow mut`/`ref mut`, qualified
object literals (`app.model.Person { … }`), reference type annotations, and the
`;` after a match case body is optional.

**Runtime deviation** — a closure that captures a value:

```nxl
let a = 10;
let f = fn() -> Int { return a + 1; };
print(f());
```

observed `11` on the VM and `101` on the JavaScript backend. The backend
passed the closure's whole capture *array* where the captured *value* was
expected, and the array's name shadowed the captured variable's name.

**Classification deviation** — the A5 conformance matrix classified
"match statement and expression" as implemented; only the statement form
lowers.

## Implemented changes

`specifications/nxl-grammar.ebnf` (rewritten):

- The `impl` head may carry a type list (`impl Box<T>`,
  `impl Greeter for Box<Int>`, `impl Repository<Int> for Repo`).
- `export` and `extern` blocks are statements; the extern function form
  (including the `as "symbol"` alias) is described.
- `?.` is a member access; `new` is a primary expression; `borrow`/`ref`
  take an optional `mut`.
- A reference type annotation is part of the type grammar.
- An object literal names a type by a bare name or a qualified path.
- A match case body ends with an optional `;`; the `or` pattern is a rule of
  its own.

`specifications/language-specification.md`:

- The trait/interface, `where`, generic-method, collections and `Option`
  examples were corrected.
- The fragments are marked in the fence (`nxl fragment`).
- The status of the `match` expression, the `new` expression and the `use`
  keyword is stated.

`specifications/language-conformance.md`:

- The `match` statement and expression are classified separately.
- A new section, **Specification deviations (Module 3.1, A7)**, records every
  deviation found and how it was closed.

`compiler/src/backend.rs`:

- The JavaScript backend now passes the captured values positionally and
  destructures the capture array, so a captured value reaches the closure
  body. The VM and the JavaScript backend agree again.

`compiler/tests/module_3_1_a7_tests.rs` (new): the conformance suite.

## The conformance suite

- **Specification examples.** Every `nxl` block in the specification is
  compiled; a block that is a fragment is marked `nxl fragment` and skipped.
  A second test fails when a block neither compiles nor is marked — so a
  broken example cannot hide behind a marker.
- **Grammar forms.** Each form the grammar describes is compiled and must be
  accepted, or refused with the documented diagnostic when it is deferred.
- **Semantics.** The ownership rules, the catch rules, the string and
  interpolation behaviour, the control flow and the actor behaviour are
  executed on the VM **and** on the JavaScript backend, and the two must
  agree with each other and with the specification.
- **Cross-module conformance.** Imports, aliases, generic types, traits and
  methods resolve identically across modules, and a type error in an imported
  module points at that module.
- **The artefacts agree.** The matrix classifies the deferred forms and
  records the deviations; the grammar describes the accepted syntax.

## Regression evidence

- New A7 suite `compiler/tests/module_3_1_a7_tests.rs`: **14/14 passed**.
- Preserved suites: Module 3.0 Gate 2 **25/25**, A2 **15/15**, A3 **19/19**,
  A4 **28/28**, A5 **30/30**. `generics_tests` 46, `language_frontend_tests`
  129, `compiler_tests` 351, `nls_tests` and `ide_tests` green.
- Full workspace suite: **43 suites green**; the only failing target is
  `ffi_tests` with the two known environment-only failures
  (`guest_error_propagates`, `python_bridge_calls_functions` need `python`) —
  environment-dependent, unrelated to A7, and unchanged from the accepted
  baseline.
- `cargo fmt --all -- --check`: exit 0. `cargo build --bin nxlc`: exit 0.
  `cargo clippy --workspace --all-targets`: exit 0 (pre-existing `cli.rs`
  warnings only; no warning in the files changed for A7).

## Preserved state

- No Git staging, committing, pushing or history operations performed. HEAD is
  still `cacef4e58da4246ee0f9cc2aa79bf50b792d8b06` on `main`; no stashes.
- `final_prompt.txt` SHA-256 unchanged (`D61FB5FE…`).
- `compiler/tests/module_3_0_gate2_tests.rs` hash unchanged (`337A515C…`).
- `compiler/src/vm.rs` hash unchanged (`BC015052…`).
- Accepted Module 3.0 and A2–A6 working-tree changes remain in the tree,
  uncommitted.
- The A3 generic strategy (type erasure with signature instantiation), the A4
  static-check rules and the A6 diagnostic contract are unchanged.

## Known limitations / unresolved risks

- `python` is not installed in the host environment (pre-existing; blocks two
  ffi tests only).
- A7 reconciled the specification, the grammar and the compiler. It did **not**
  implement the deferred constructs: map and set literals, tuple values and
  patterns, `Option`/`Result` values, `null`, `?.`, `new`, `yield`, `unsafe`,
  the bitwise/shift/`in`/`is`/`..` operators, the `match` expression and
  generic class construction remain deferred, each refused with a named
  diagnostic. They are listed with their reasons in
  `specifications/language-conformance.md`.
- The grammar describes the accepted syntax; it does not describe the
  standard library, the `impl` `where` clause (the parser does not accept
  one) or the `extern` calling conventions beyond the C ABI.
- The conformance suite runs the JavaScript backend only when Node is
  available; the VM half always runs.
- The specification's *narrative* (design goals, the ecosystem description)
  is not machine-checked; only its examples, its status claims and the
  grammar are.

## Next step

MODULE 3.1 (A7) COMPLETE — the A-series is complete. STOP for approval: the
A-series evidence can now be reviewed as a whole before the programme moves
to its next stage. A8 and any subsequent module remain unauthorised.

## Acceptance

The PROMPT 08 scope is implemented: the specification, the grammar, the
compiler, the runtime and the supported backends now describe one language;
the deviations that were found are published and closed; the one runtime
divergence was fixed; and an automated suite keeps the three artefacts and
the two backends in agreement.
