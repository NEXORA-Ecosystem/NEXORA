# MODULE 3.1 — A3 IMPLEMENTATION REPORT

Module: 3.1 (A3) — Complete Generic Type System
Source programme: `final_prompt.txt` — PROMPT 04 — A3
Status: IMPLEMENTED AND REGRESSED — STOP for approval before any later module
Date: 2026-11-11
Platform: Windows x64 (Rust 1.99.0 / cargo, Node 24.19.0)

## Summary

Implemented the authorised Module 3.1 scope (**A3**: complete generic type
system) on top of the accepted Module 3.0 Gate 2 and A2 working trees.

The generic type system now covers the whole PROMPT 04 scope: generic
functions, generic structs, generic enums, **generic methods** (new), multiple
type parameters, nested generic types, explicit generic arguments, generic
inference, generic constraints, trait/interface bounds, generic aliases,
generic return types, generic references, cross-module generics, type
substitution, generic instance identity and generic diagnostics.

The missing capability was generic methods: the parser could not read an
`impl` head with a type list at all, so `impl Box<T> { ... }`,
`impl Greeter for Box<T> { ... }`, `impl Greeter for Box<Int> { ... }` and
`impl Repository<Int> for Repo { ... }` were all parse errors. A generic alias
was also not expanded where it is constructed.

## Baseline findings (A3 defects found before implementation)

Reproduced with probe projects under `%TEMP%\a3probe`:

- `impl Box<T> { ... }` → `NXL1001` "expected '{' after impl target": generic
  methods were not expressible at all.
- `impl Greeter for Box<Int> { ... }` → `NXL1001`: a trait implementation on
  an instantiated generic was not expressible.
- `impl Repository<Int> for Repo { ... }` → `NXL1001`: a trait instantiation
  was not expressible.
- A method of a generic `impl` could not see the impl's type parameter: `T`
  was reported as an unknown type (`NXL2004`).
- A generic method call was not instantiated: `box.get()` on a `Box<Int>`
  produced an `Unknown` result, so `let text: String = box.get()` was
  accepted.
- A generic method's `where` bound was never checked, because no
  instantiation happened at the call site.
- A generic alias was not expanded where it is constructed:
  `Pair<Int> { value: 5 }` → `NXL2004` "unknown type 'Pair'" (the alias
  expanded in annotations but not in object literals).

Baseline test state: every suite green except the two known environment-only
`ffi_tests` failures (`guest_error_propagates`, `python_bridge_calls_functions`
need `python`, which is not installed on this host).

## Implemented changes

- `compiler/src/ast.rs`: `ImplBlock` carries the written type list of the
  trait head (`trait_type_list`) and of the target (`target_type_list`).
- `compiler/src/parser.rs`: an `impl` head accepts an optional type list, on
  the trait head (`impl Repository<Int> for Repo`) and on the target
  (`impl Box<T>`, `impl Greeter for Box<Int>`); the lists are kept verbatim and
  resolved against the program's declarations during lowering.
- `compiler/src/nir.rs`:
  - method signatures are registered with the method's own type parameters in
    scope, so a generic method's annotations resolve to type parameters;
  - an `impl` type list is split into instantiation arguments (names the
    program already knows) and type parameters (every other name); the trait
    head and the target head are checked against their own arities, and both
    sets of parameters are in scope for the impl's methods;
  - a method inherits the type parameters its own annotations mention; a
    method that declares its own type parameters keeps those exclusively;
  - `impl` arity is checked: instantiation arguments against the instantiated
    type, type parameters against the implemented type (`NXL2001`);
  - a method call on a generic receiver is instantiated at the receiver's
    type arguments: the parameter list, the result type and the `where` bounds
    are the instantiated ones (`NXL2014` for an unsatisfied bound);
  - an object literal expands a transparent alias where it is written, so a
    generic alias constructs the aliased type.
- `compiler/tests/module_3_1_a3_tests.rs`: new A3 regression suite (19 tests).
- `specifications/language-specification.md` §12: §12.1 generic methods, §12.2
  the type model (type parameter, nominal type, structural type, type
  instance, runtime type information), §12.3 the selected strategy.
- `docs/04-language-reference.md`, `PRODUCTION_READINESS.md`: generic methods
  and the strategy recorded.

## Type model and strategy (selected, single, documented)

Five kinds of type are distinguished, each with one identity rule: type
parameter (name inside its declaration, erased in bodies), nominal type
(qualified declaration name), structural type (`Array<Int>`, `&T`,
`Optional<T>` — the shape), type instance (`Box<Int>` — the nominal identity
plus a fingerprint of the arguments) and runtime type information (the
nominal base name only; the arguments are erased).

The selected strategy is **type erasure with signature instantiation**, not
monomorphisation: a generic body is lowered once and checked against erased
parameters, and every call site resolves its own type arguments (written or
inferred) and substitutes them into the signature it calls. There is exactly
one strategy in the compiler: no generic body is cloned per instantiation and
no generic call is left uninstantiated. Documented in
`specifications/language-specification.md` §12.3.

## Regression evidence

- New A3 suite `compiler/tests/module_3_1_a3_tests.rs`: **19/19 passed**.
- Preserved A2 suite `compiler/tests/module_3_1_a2_tests.rs`: **15/15 passed**.
- Preserved Module 3.0 Gate 2 suite: **25/25 passed**.
- `generics_tests`: **46 passed**. `language_frontend_tests`: **129 passed**.
  `compiler_tests`: **351 passed**. `type_system_baseline_tests`: 35 passed.
- Full workspace suite: all suites pass except the two known environment-only
  `ffi_tests` failures (`guest_error_propagates`, `python_bridge_calls_functions`
  need `python`) — unchanged from the accepted baseline.
- `cargo fmt --all -- --check`: exit 0. `cargo build --bin nxlc`: exit 0.
  `cargo clippy --workspace --all-targets`: exit 0 (pre-existing `cli.rs`
  warnings only; no warning in the files changed for A3).
- Backend behaviour checked: the VM runs generic methods and generic trait
  implementations, and the JavaScript backend emits the generic method into
  the method table (`__nxl_methods["Box#get"]`); a Node run of the emitted
  program produces the expected output.

## Preserved state

- No Git staging, committing, pushing or history operations performed. HEAD is
  still `cacef4e58da4246ee0f9cc2aa79bf50b792d8b06` on `main`; no stashes.
- `final_prompt.txt` SHA-256 unchanged (`D61FB5FE…`).
- `compiler/tests/module_3_0_gate2_tests.rs` hash unchanged (`337A515C…`).
- `compiler/src/vm.rs` hash unchanged (`BC015052…`).
- Accepted Module 3.0 and A2 working-tree changes remain in the tree,
  uncommitted.

## Known limitations / unresolved risks

- `python` is not installed in the host environment (pre-existing; blocks two
  ffi tests only).
- A type list on an `impl` head accepts plain identifiers only: a qualified
  type argument (`Box<app::box::Thing>`) cannot be written yet.
- An `impl` type list is read as instantiation arguments only for names the
  program already knows; a user type whose name collides with a type
  parameter name (`struct T`) would be read as an argument.
- Generic classes cannot be constructed with type arguments yet
  (`Holder<Int>(...)` is refused with `NXL2014`); the class-method
  inheritance is in place for when construction lands.
- A field read through a reference is not supported by the VM
  (`cannot read field 'x' on <ref S>`); this is pre-existing and applies to
  plain structs as well.
- Method arguments are not type-checked against the method's parameter types
  (only reference tracking is), as for non-generic methods; full argument
  validation belongs to A4.
- Monomorphisation is deliberately not implemented (documented decision), and
  the runtime cannot distinguish two instantiations of one generic type.

## Next step

MODULE 3.1 (A3) COMPLETE — STOP for approval before starting A4 (Static Type
Safety and Semantic Enforcement) or any later item.

## Acceptance

The PROMPT 04 scope is implemented, the type model and the
erasure-versus-monomorphisation decision are documented, unsupported
constructs are rejected explicitly, and the accepted Module 3.0 Gate 2 suite,
the accepted A2 suite and the language frontend suite are re-verified green.
