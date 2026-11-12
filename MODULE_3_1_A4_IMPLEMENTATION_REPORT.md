# MODULE 3.1 — A4 IMPLEMENTATION REPORT

Module: 3.1 (A4) — Static Type Safety and Semantic Enforcement
Source programme: `final_prompt.txt` — PROMPT 05 — A4
Status: IMPLEMENTED AND REGRESSED — STOP for approval before any later module
Date: 2026-11-11
Platform: Windows x64 (Rust 1.99.0 / cargo, Node 24.19.0)

## Summary

Implemented the authorised Module 3.1 scope (**A4**: static type safety and
semantic enforcement) on top of the accepted Module 3.0 Gate 2, A2 and A3
working trees.

The selected generic strategy is unchanged: **type erasure with signature
instantiation** (A3, §12.3 of the language specification). A4 only adds the
static checks around it — it does not add a second strategy and does not
change how generic code is lowered.

Delivered the PROMPT 05 scope: assignment compatibility, function argument
validation, return type validation, struct field assignment, enum payload
validation, array element validation, map key/value validation (maps are
refused explicitly, `NXL2007`), reference read/write validation, mutable and
immutable references, ownership transfer, use-after-move detection, borrow
conflicts, generic substitution checks, dispatch rules, and the exact
boundary between a static type and a dynamic one.

## Baseline findings (A4 defects found before implementation)

Reproduced with probe projects under `%TEMP%\a4probe`:

- **Method arguments were not type-checked.** `s.take("text")` on a method
  declared `fn take(amount: Int)` was accepted; the same held for class
  methods, generic methods and spawned method calls.
- **Method argument counts were not checked.** `s.take(1, 2)` and `s.take()`
  were both accepted.
- **Closure calls were not type-checked.** `f("text")` on
  `fn(x: Int) -> Int` was accepted (only reference tracking was checked).
- **Reassignment was not type-checked.** `let mut x: Int = 1; x = "text";`
  was accepted.
- **A known result type was dropped to a dynamic one.** A method call and a
  closure call both produced an unknown result, so `let s: String = s.get();`
  (method declared `-> Int`) and `let s: String = f(1);` were accepted — an
  invalid typed assignment passing because an internal type had become
  unknown.
- **Method signature annotations were misaligned with their parameters.**
  The implicit `self` occupied a parameter slot but no annotation slot, so a
  generic method's parameter was substituted from the erased type instead of
  the written annotation. The result was a wrong substituted type and an
  unreadable diagnostic (`expected &[unresolved]`).
- **An immutable borrow was accepted by a `&mut` parameter.** The callee could
  write through a borrow the caller never gave it.
- **A nested body ended the enclosing function.** Lowering a closure reset
  the function context, so a valid program with a `return` after a closure was
  rejected with `NXL2010`.

Baseline test state: every suite green except the two known environment-only
`ffi_tests` failures (`guest_error_propagates`, `python_bridge_calls_functions`
need `python`, which is not installed on this host).

## Implemented changes

`compiler/src/nir.rs`:

- **Assignment compatibility.** A binding records the type it was declared
  with (the written annotation, otherwise the inferred type of the
  initialiser); a later assignment must fit it (`NXL2001`). Field, element
  and nested-place assignments were already checked and keep their rule; a
  generic value keeps its instantiation (`Box<Int>` and `Box<String>` are not
  interchangeable).
- **Call argument validation.** One rule for every call whose target is known:
  the argument count must match the declared parameter count (`NXL2009`), and
  each argument must fit its parameter type (`NXL2001`), after the generic
  substitution. Applied to functions, methods, class methods, spawned method
  calls and calls through a closure value.
- **Method signatures.** A method's parameter annotations now line up with
  its parameter list (the implicit `self` occupies the first slot), so a
  generic method's parameter is substituted from the written annotation.
- **Result types.** A method call carries the declared (or instantiated)
  result type of its target, and a call through a closure value carries the
  closure's declared result type. A known type is never dropped to a dynamic
  one.
- **References.** A mutable reference parameter requires a mutable borrow
  (`NXL2015`); a `&mut T` fits a `&T` parameter, because mutability is a
  borrow-level property and not part of the type identity.
- **Nested bodies.** Lowering a nested function restores the enclosing
  function's context instead of clearing it.

`compiler/tests/module_3_1_a4_tests.rs`: new A4 regression suite (28 tests).

`specifications/language-specification.md` §19.5 (static type checking, the
dynamic boundary, dispatch rules), `docs/04-language-reference.md` and
`PRODUCTION_READINESS.md`: the rules recorded.

## The dynamic boundary (defined exactly)

A value is dynamic only when the compiler cannot determine its type: an
unannotated parameter, a call through an unresolved function value, a receiver
whose type is unknown, a closure without a declared result type, and a type
parameter inside a generic body. A dynamic value is compatible with every
type. A dynamic value never *replaces* a known type: where the program
declares a type (return type, method result, closure result, field
annotation, parameter annotation), the compiler uses it. This is the rule that
makes "no invalid typed assignment passes because an internal type was
converted to Unknown" true.

Dispatch: NEXORA has no overloading and no dispatch on argument types; a
duplicate declaration is `NXL2005`. A method call on a receiver that does
not declare the method remains a run-time error by design (method dispatch is
dynamic); the arguments of a declared method are checked statically.

## Regression evidence

- New A4 suite `compiler/tests/module_3_1_a4_tests.rs`: **28/28 passed**.
- Preserved A3 suite: **19/19 passed**. Preserved A2 suite: **15/15 passed**.
  Preserved Module 3.0 Gate 2 suite: **25/25 passed**.
- `generics_tests`: 46 passed. `language_frontend_tests`: 129 passed.
  `compiler_tests`: 351 passed. `type_system_baseline_tests`: 35 passed.
- Full workspace suite: **40 suites green**; the only failing target is
  `ffi_tests` with the two known environment-only failures
  (`guest_error_propagates`, `python_bridge_calls_functions` need `python`) —
  unchanged from the accepted baseline, and unrelated to A4.
- `cargo fmt --all -- --check`: exit 0. `cargo build --bin nxlc`: exit 0.
  `cargo clippy --workspace --all-targets`: exit 0 (pre-existing `cli.rs`
  warnings only; no warning in the files changed for A4).
- Backend parity: the A4 suite runs a valid program on the VM and through the
  JavaScript runtime and compares the output (Node-gated, skipped when Node
  is absent); the JavaScript backend emits the same accepted programs, and
  the negative tests prove the program is refused at compile time, so no
  backend ever runs it.

## Preserved state

- No Git staging, committing, pushing or history operations performed. HEAD is
  still `cacef4e58da4246ee0f9cc2aa79bf50b792d8b06` on `main`; no stashes.
- `final_prompt.txt` SHA-256 unchanged (`D61FB5FE…`).
- `compiler/tests/module_3_0_gate2_tests.rs` hash unchanged (`337A515C…`).
- `compiler/src/vm.rs` hash unchanged (`BC015052…`).
- Accepted Module 3.0, A2 and A3 working-tree changes remain in the tree,
  uncommitted.
- `cargo fmt --all` (run as part of the A4 verification) reformatted
  `compiler/tests/module_3_1_a3_tests.rs`; the change is whitespace only and
  the suite still passes 19/19.
- The A3 generic strategy (type erasure with signature instantiation) is
  unchanged.

## Known limitations / unresolved risks

- `python` is not installed in the host environment (pre-existing; blocks two
  ffi tests only).
- The dynamic boundary is still gradual: a value that reaches a call site
  through an unannotated parameter is not checked. That is the documented
  boundary, not a hole in a known type.
- A method call on a receiver whose type is known but which does not declare
  the method stays a run-time error (dynamic dispatch by design); only the
  arguments of a declared method are checked statically.
- Method *arguments* are checked against the parameter types, but the
  parameter types of a method reached through an unresolvable receiver are
  unknown, so that call stays dynamic.
- A generic body is still checked against erased parameters; the concrete
  checks happen at the call sites (A3 strategy, unchanged).
- Struct field *reads* through a reference are not supported by the VM
  (`cannot read field 'x' on <ref S>`); pre-existing and unrelated to A4.

## Next step

MODULE 3.1 (A4) COMPLETE — STOP for approval before starting A5 (Language
Completeness) or any later item.

## Acceptance

The PROMPT 05 scope is implemented with the exact semantics of the dynamic
boundary documented, unsupported constructs are still rejected explicitly, the
negative regressions prove invalid programs are refused before execution, and
the accepted Module 3.0 Gate 2, A2 and A3 suites are re-verified green.
