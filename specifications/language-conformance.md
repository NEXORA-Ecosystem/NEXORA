# NEXORA Language Conformance Matrix

Module: 3.1 (A5) — Language Completeness
Status: authoritative inventory of the accepted NXL language as implemented
Evidence date: 2026-12-16 (P4R.5 reconciliation). Historical baseline: 2026-11-11 working tree based on commit `cacef4e` plus Module 3.0 Gate 2/A2-A4 changes; rows reconciled in P4R.5 against current implementation/tests in this workspace (dirty/uncommitted worktree, not a committed release baseline).

This matrix is the evidence-based answer to "what does NEXORA actually
implement?". It covers every construct the parser accepts
(`specifications/nxl-grammar.ebnf`), and for each one records the AST form,
the lowering status, the runtime status, the backend status and the
evidence/status classification.

The inventory was produced by running one small program per construct through
the whole pipeline (`nxl check`, `nxl run`, `nxl build`) and comparing the
result with the specification. The classification is locked by
`compiler/tests/module_3_1_a5_tests.rs`, so a change in behaviour without a
change in this matrix fails the conformance suite.

## Implemented vs design-level (Programme C2 Phase 1 reconciliation)

This matrix is the authoritative record of what is **implemented**. Every row
with status `Implemented`, `Partially implemented` or `Experimental` names its
regression test in the `Evidence` column; the machine-readable ID appendix
below is executed by `compiler/tests/conformance_tests.rs`, which asserts exact
VM output, exact `NXL####` refusals and declared backend outcomes.

[`specifications/language-specification.md`](language-specification.md) is the
**design** specification. Its broader goals, semantics and examples (for
example `Option`/`Result` values, trait objects, relative imports and privacy,
nullability, coroutines, and full generic monomorphisation) are not claims of
implementation. A construct not recorded here is not implemented, even if it
appears in the design specification or the grammar. The implemented subset is
summarised in [`docs/04-language-reference.md`](../docs/04-language-reference.md),
and per-backend support is declared in
[`backend-capability-matrix.md`](backend-capability-matrix.md).

Known divergence found by the Phase 1 harness: `LC-024` (conditional
expression) prints `1` on the VM but fails on the JavaScript backend because
the emitted conditional result variable is declared inside the `if` branch. It
is locked as `diverges` in the capability matrix; the fix belongs to WS-01.

## Status vocabulary

| Status | Meaning |
| --- | --- |
| Implemented | The construct has a complete path: parsed, lowered, executed by the VM, and emitted by the JavaScript backend. |
| Partially implemented | The construct works for the documented subset; the gap is stated in the same row. |
| Experimental | The construct works, but the model or its guarantees are still changing. |
| Parsed but not lowered | The parser accepts it and the compiler refuses it with a named diagnostic. It has no semantics. |
| Unsupported | The construct is recognised and deliberately refused (for example a VM-only module in a backend that cannot run it). |
| Not implemented | No parser, lowering or runtime support exists. |

"Parsed" never implies type checking, lowering or runtime support.

## Declarations

| Construct | AST | Lowering | VM | JS | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| `let` binding, `mut`, `const` | `Statement::Let` | lowered | yes | yes | Implemented | `language_frontend_tests` Phase 1 |
| Binding with a type annotation | `Statement::Let` | lowered, type checked | yes | yes | Implemented | A4 suite |
| Function, block body | `Statement::Function` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Function, `=>` expression body | `Statement::Function` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `async fn` | `Statement::Function` | lowered as a plain function | yes | yes | Experimental | `language_frontend_tests` concurrency |
| Generic function, explicit type arguments | `Statement::Function` | lowered, substituted | yes | yes | Implemented | `generics_tests` |
| Generic function, inferred type arguments | `Statement::Function` | lowered, inferred | yes | yes | Implemented | `generics_tests` |
| A generic call passing the caller's own type parameter (`inner<T>(x)`) | `Statement::Function` | lowered, instantiated with the erased parameter | yes | yes | Implemented | A5 suite |
| The same call with the type argument inferred (`inner(x)`) | `Statement::Function` | refused (`NXL2014`) | — | — | Partially implemented | `cannot infer type argument 'T' for 'inner'; add explicit type argument(s)` |
| `where T: Bound` constraint | `GenericConstraint` | validated, enforced per instantiation | yes | yes | Implemented | `generics_tests`, A3 suite |
| A `where` bound on a parameter passed on to another generic call | `GenericConstraint` | the enclosing function must declare the same bound | yes | yes | Implemented | A5 suite |
| `struct` | `Statement::TypeDeclaration` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Generic `struct` | `Statement::TypeDeclaration` | lowered, instantiated | yes | yes | Implemented | `generics_tests` |
| `class`, auto-constructor, `init` | `Statement::TypeDeclaration` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Generic `class` | `Statement::TypeDeclaration` | declaration lowered; construction with type arguments refused (`NXL2014`) | — | — | Partially implemented | `class or actor 'C' does not accept type arguments yet` |
| `actor` | `Statement::TypeDeclaration` | lowered, mailbox channel | yes | yes | Experimental | `language_frontend_tests` actors |
| `interface` / `trait` | `Statement::TypeDeclaration` | declaration and contract checks | yes | yes | Partially implemented | no trait objects, no trait-typed values |
| Generic `interface` / `trait` | `Statement::TypeDeclaration` | declaration and contract checks | yes | yes | Partially implemented | instantiation `impl I<Int> for S` works |
| `enum`, payloads | `Statement::TypeDeclaration` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Generic `enum` | `Statement::TypeDeclaration` | lowered, instantiated | yes | yes | Implemented | `generics_tests` |
| `type` alias (nominal) | `Statement::TypeAlias` | transparent, expanded | yes | yes | Implemented | A2 suite |
| Generic `type` alias | `Statement::TypeAlias` | transparent, expanded where written | yes | yes | Implemented | A3 suite |
| `impl` block | `Statement::ImplBlock` | lowered, methods registered | yes | yes | Implemented | `language_frontend_tests` |
| Generic `impl` block, `impl Box<T>` | `Statement::ImplBlock` | lowered, instantiated per receiver | yes | yes | Implemented | A3 suite |
| `impl Trait for Type`, `impl Trait for Box<T>`, `impl Trait for Box<Int>` | `Statement::ImplBlock` | lowered | yes | yes | Implemented | A3 suite |
| `impl Trait<Int> for Type` | `Statement::ImplBlock` | lowered | yes | yes | Implemented | A3 suite |
| `extern` block (C ABI) | `Statement::ExternBlock` | lowered to a foreign call | yes | refused (`NXL2007`) | Experimental | `cabi_tests`, `ffi_tests` |
| `module` declaration | `Statement::Module` | validated against the file path | yes | yes | Implemented | A2 suite |
| `import`, `import ... as`, `from ... import` | `Statement::Import` | lowered, resolved | yes | yes | Implemented | A2 suite |
| `export` | `Statement::Export` | lowered | yes | yes | Implemented | `language_frontend_tests` |

## Statements and control flow

| Construct | AST | Lowering | VM | JS | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| `if` / `else` / `else if` | `Statement::If` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `while` | `Statement::While` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `loop` | `Statement::Loop` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `for x in array` | `Statement::For` | lowered | yes | yes | Implemented | `for_in_iterates_arrays` |
| `for x in n` (integer range) | `Statement::For` | lowered | yes | yes | Implemented | `for_in_iterates_integer_ranges` |
| `for x in <non-iterable>` | `Statement::For` | lowered; the runtime reports it | yes | yes | Partially implemented | `for_in_rejects_non_iterables_loudly` (`NXL9001`) |
| `break`, `continue` | `Statement::Break` / `Continue` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `return` | `Statement::Return` | lowered, return type checked | yes | yes | Implemented | A4 suite |
| `throw` | `Statement::Throw` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `try` / `catch` / `finally` | `Statement::Try` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `catch e: T` (typed catch) | `CatchClause` | annotation resolved | yes | yes | Implemented | Gate 2 suite |
| `match` statement | `Statement::Match` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `match` expression (`let x = match v { … }`) | `ExpressionKind::Match` | refused (`NXL2007`) | — | — | Parsed but not lowered | `this expression is parsed but is not lowered yet` |
| Match patterns: literal, binding, wildcard, `\|` alternatives, guard | `PatternKind` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Match patterns: struct, enum payload | `PatternKind::Struct` / `Variant` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Match patterns: tuple, array | `PatternKind::Tuple` / `Array` | refused (`NXL2007`) | — | — | Parsed but not lowered | `tuple and array patterns are not supported yet` |
| `yield` | `Statement::Yield` | refused (`NXL2007`) | — | — | Parsed but not lowered | `this language construct is parsed but is not lowered yet` |
| `unsafe` block | `Statement::Unsafe` | refused (`NXL2007`) | — | — | Parsed but not lowered | `this language construct is parsed but is not lowered yet` |
| Redeclaring a name | `Statement::Let` | refused (`NXL2005`), in the same scope and in an enclosing one | — | — | Implemented (deliberate rule) | `rejects_duplicate_for_loop_binding_in_current_scope` |

## Expressions

| Construct | AST | Lowering | VM | JS | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| Integer, float, boolean literals | `ExpressionKind::Integer` / `Float` / `Boolean` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Numeric bases (`0x`, `0b`), digit underscores | lexer | lowered | yes | yes | Implemented | `language_frontend_tests` |
| String literals (`"…"`, `'…'`, raw `` `…` ``) | `ExpressionKind::String` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| String interpolation | `ExpressionKind::InterpolatedString` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Character literal (`'c'`) | `ExpressionKind::Character` | refused (`NXL2007`) | — | — | Parsed but not lowered | `this expression is parsed but is not lowered yet` |
| `null` literal | `ExpressionKind::Null` | refused (`NXL2007`) | — | — | Parsed but not lowered | `this expression is parsed but is not lowered yet` |
| Array literal | `ExpressionKind::Array` | lowered, element types checked | yes | yes | Implemented | `language_frontend_tests` |
| Object literal (struct construction) | `ExpressionKind::Object` | lowered, field types checked | yes | yes | Implemented | `language_frontend_tests` |
| Generic object literal (`Box<Int> { … }`) | `ExpressionKind::Object` | lowered, instantiated | yes | yes | Implemented | `generics_tests` |
| Map literal (`{ "k": v }`, String keys) | `ExpressionKind::Map` | lowered to `std::collections::empty_map`/`insert` (String keys, homogeneous values) | yes | yes | Implemented | `module_3_1_a5_tests::a5_map_literals_are_now_lowered_but_sets_and_tuples_are_refused`, `language_frontend_tests` |
| Set literal (`{ v, … }`) | `ExpressionKind::Set` | refused (`NXL2007`) | — | — | Parsed but not lowered | `this expression is parsed but is not lowered yet` |
| Tuple literal and tuple expression | `ExpressionKind::Tuple` | refused (`NXL2007`) | — | — | Parsed but not lowered | `this expression is parsed but is not lowered yet` |
| Closure literal | `ExpressionKind::Function` | lowered, parameters and result type checked | yes | yes | Implemented | A4 suite |
| Generic closure literal | `ExpressionKind::Function` | lowered; explicit type arguments refused (`NXL2014`) | — | — | Partially implemented | `'f' is a function value, not a named generic function` |
| Conditional expression (`c ? a : b`) | `ExpressionKind::Conditional` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Call, member access, index read | `ExpressionKind::Call` / `Member` / `Index` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| Method call (dynamic dispatch) | `ExpressionKind::Call` on a `Member` | lowered, arguments checked against the signature | yes | yes | Implemented | A4 suite |
| `?.` safe navigation | `ExpressionKind::Member { null_safe }` | refused (`NXL2007`) | — | — | Parsed but not lowered | `safe navigation (?.) is not supported yet` |
| `new` expression | `ExpressionKind::New` | refused (`NXL2007`) | — | — | Parsed but not lowered | `class instantiation with 'new' is not supported yet` |
| `async { … }` block | `ExpressionKind::AsyncBlock` | lowered | yes | refused (`NXL2007`) | Experimental | `concurrent tasks need the VM` |
| `spawn expr` | `ExpressionKind::Spawn` / `SpawnCall` | lowered | yes | refused (`NXL2007`) | Experimental | `concurrent tasks need the VM` |
| `await expr` | `ExpressionKind::Await` | lowered | yes | refused (`NXL2007`) | Experimental | `concurrent tasks need the VM` |
| `channel<T>()` | `ExpressionKind::Channel` | lowered | yes | yes | Experimental | `concurrency_tests` |
| String indexing (`s[0]`) | `ExpressionKind::Index` | refused (`NXL3001`) | — | — | Parsed but not lowered | `index read requires an array value, found String` |

## Operators

| Operator | AST | Lowering | VM | JS | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| `+ - * /` on numbers | `BinaryOperator` | lowered, operands checked | yes | yes | Implemented | `language_frontend_tests` |
| `%` on integers | `BinaryOperator::Remainder` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `+` on strings | `BinaryOperator::Add` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `== != < <= > >=` | `BinaryOperator` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `and or not` (boolean) | `BinaryOperator::And` / `Or`, `UnaryOperator::Not` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `!` (boolean negation) | `UnaryOperator::Not` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `-` (numeric negation) | `UnaryOperator::Negate` | lowered | yes | yes | Implemented | `language_frontend_tests` |
| `ref`, `borrow`, `borrow mut`, `move` | `UnaryOperator::Reference` / `Borrow` / `Move` | lowered, ownership checked | yes | yes | Implemented | `ownership_tests` |
| `= += -= *= /= %=` | `AssignmentOperator` | lowered, types checked | yes | yes | Implemented | A4 suite |
| `& \| ^ << >>` | `BinaryOperator::BitAnd` … | refused during lowering (`NXL2001`) | — | — | Parsed but not lowered | `operator '&' is not supported yet` |
| `in` | `BinaryOperator::In` | refused during lowering (`NXL2001`) | — | — | Parsed but not lowered | `operator 'in' is not supported yet` |
| `is` | `BinaryOperator::Is` | refused during lowering (`NXL2001`) | — | — | Parsed but not lowered | `operator 'is' is not supported yet` |
| `..` (range) | `BinaryOperator::Range` | refused during lowering (`NXL2001`) | — | — | Parsed but not lowered | `operator '..' is not supported yet` |

## Types

| Type | AST | Lowering | VM | JS | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| `Int`, `Float`, `Bool`, `String`, `Void` | `TypeAnnotation` | lowered | yes | yes | Implemented | `type_system_baseline_tests` |
| `Array<T>`, `[T]` | `TypeAnnotation` | lowered, element type checked | yes | yes | Implemented | `language_frontend_tests` |
| `Option<T>` / `Optional<T>` | `TypeAnnotation` | recognised as one identity; no value exists | — | — | Partially implemented | no `Some`/`None`, no pattern |
| `Result<T, E>` | `TypeAnnotation` | recognised as an identity; no value exists | — | — | Partially implemented | no `Ok`/`Err` |
| `Map<K, V>` | `TypeAnnotation` | recognised as an identity; String-keyed map values are supported (literals + `std.collections`) | yes | yes | Implemented (String keys only; homogeneous values) | `module_3_1_a5_tests`, `language_frontend_tests` |
| `(A, B)` tuple type | `TypeAnnotation` | recognised as an identity; no value exists | — | — | Partially implemented | tuple expressions are refused |
| `Char`, `Byte`, `Date`, `Time`, `Duration` | `TypeAnnotation` | refused (`NXL2004`) | — | — | Not implemented | `unknown type 'Char'` |
| `&T`, `&mut T` | `TypeAnnotation` | lowered, borrow checked | yes | yes | Implemented | `ownership_tests` |
| `fn` types | `TypeAnnotation` | refused (`NXL2004`) | — | — | Not implemented | no first-class function types |

## Modules and the standard library

| Construct | Status | Evidence |
| --- | --- | --- |
| Nested module paths, module aliases, selected imports | Implemented | A2 suite |
| Cross-module types, functions, impl blocks, generics, generic methods | Implemented | A2 suite, A3 suite |
| `std.math`, `std.strings`, `std.crypto` | Implemented (VM and JS) | `language_frontend_tests` stdlib parity |
| `std.collections` (lists + String-keyed maps) | Implemented (VM and JS; callback ops runtime-executed) | `language_frontend_tests`, `stdlib.rs` |
| `std.json` | Implemented (VM and JS) | `language_frontend_tests`, `stdlib.rs` |
| `std.nuf` | Implemented (pure transforms; no blocking I/O) | `language_frontend_tests`, `stdlib.rs` |
| `std.db` | Experimental / VM-only (SQLite verified by workspace evidence; other drivers code-present but unverified) | `stdlib.rs`, `phase_3_task_api_tests.rs`, P4R.3 report |
| `std.http`, `std.networking`, `std.concurrency` | Experimental (VM only) | refused by the JS backend with `NXL2007` |
| Relative imports, privacy, re-exports | Not implemented | documented as limits in `docs/04-language-reference.md` |

## Backends

| Backend | Status | Evidence |
| --- | --- | --- |
| VM | Implemented (authoritative runtime) | every suite runs on it |
| JavaScript | Partially implemented: the documented subset | `language_frontend_tests` (JS parity cases), `backend_wiring_tests` (wiring/smoke), A5/A6 conformance suites |
| WebAssembly | Partially implemented: a core subset | `wasm_backend_tests` |
| Rust | Partially implemented: a small straight-line subset + limited control-flow/error cases | `p6_rust_tests.rs`, `backend_wiring_tests`; unsupported forms refused with `NXL2007` |

## Deliberate deferrals

These constructs are in the grammar or the specification and are **not**
implemented. They are refused with a named diagnostic rather than half
supported:

| Construct | Why it is deferred | Diagnostic |
| --- | --- | --- |
| Bitwise and shift operators | The runtimes have no path for them; the grammar keeps the spelling for a later semantics decision. | `NXL2001` "operator '&' is not supported yet" |
| `in`, `is`, `..` operators | Same: the grammar defines them, the language has no semantics. | `NXL2001` "operator 'in' is not supported yet" |
| Set literals | There is no set *value* in the NXL runtime yet; the literal would have no representation. | `NXL2007` |
| Tuple values | A tuple would need a runtime representation, a pattern form and backend support; the annotation is recognised meanwhile. | `NXL2007` |
| `Option`/`Result` values | The types are recognised; the constructors (`Some`/`None`, `Ok`/`Err`) and their patterns are not designed yet. | `NXL2007` |
| `null` and `?.` | Nullability is explicit in NEXORA; a null value would contradict `Option<T>`. | `NXL2007` |
| `Char` and other scalar types | Not designed; `String` carries the text. | `NXL2004` |
| `yield`, `unsafe` | Reserved for coroutines and unchecked blocks; neither has semantics. | `NXL2007` |
| `new` | Classes are constructed by call syntax; `new` would be a second spelling. | `NXL2007` |
| Monomorphisation | The selected generic strategy is type erasure with signature instantiation (§12.3). | — |

## Specification deviations (Module 3.1, A7)

The inventory above was reconciled against the language specification and
the grammar. These deviations were found and are now closed; the list is kept
so that a later change does not reintroduce them.

| Deviation | Resolution |
| --- | --- |
| The grammar did not describe the `impl` type lists (`impl Box<T>`), `export`, `extern` blocks, `?.`, `new`, `borrow mut`/`ref mut`, qualified object literals or the `where` clause on a match case. | The grammar was rewritten to match the accepted syntax (`specifications/nxl-grammar.ebnf`). |
| The specification's trait and interface example omitted the `;` after a method signature, so it was not a valid program. | The example was corrected. |
| The specification's `where T: Greeter` example used a trait it did not declare. | The example now declares the trait. |
| The specification's generic-method example implemented the same trait twice for one type, which the compiler rejects as a duplicate method. | The examples were split into two programs. |
| The specification showed a set literal as working code, and an uninitialised `Option` binding. | Both are now marked as fragments or as not lowered. String-keyed map literals are implemented; stale map/set-literal wording was reconciled in P4R.5. |
| The matrix classified the `match` expression as implemented; only the statement form lowers. | The matrix now classifies the two forms separately. |
| The JavaScript backend passed a closure's whole capture array where the captured value was expected, so a closure that captured a value returned the wrong result there (`101` instead of `11`). | The capture is destructured positionally; the VM and the JavaScript backend now agree. |

Every `nxl` block in the language specification is compiled by
`compiler/tests/module_3_1_a7_tests.rs`; a block that is a fragment is marked
`nxl fragment` and skipped.

## How to re-verify this matrix

```
cargo test --test module_3_1_a5_tests   # the conformance suite
cargo test --workspace --no-fail-fast   # the full regression suite
```

The conformance suite asserts, for every row above, that the construct either
lowers and runs (with the documented output) or is refused with the documented
diagnostic. A behaviour change without a matrix change fails the suite.

## Machine-readable matrix IDs (Programme C2 Phase 1)

`compiler/tests/conformance_tests.rs` is the executable matrix: each row below
is executed by `every_row_matches_its_declared_outcome_on_the_vm` (positive
output, `NXL####` lowering refusal or runtime diagnostic), and, where declared,
by `javascript_rows_agree_with_the_vm`, `wasm_and_native_rows_compile_where_declared`
or `backend_refusal_rows_match_documented_diagnostics`. `the_documented_matrices_match_this_harness`
checks the ID set, construct names and area names below, plus the backend
statuses in `specifications/backend-capability-matrix.md`, against the harness
data; negative self-tests prove that a missing or mismatched row fails the
gate. IDs are permanent and are never renumbered or reused.

| ID | Construct | Area |
| --- | --- | --- |
| LC-001 | let binding | Declarations |
| LC-002 | function declaration | Declarations |
| LC-003 | struct declaration and field access | Declarations |
| LC-004 | enum declaration and match | Declarations |
| LC-005 | class with methods | Declarations |
| LC-006 | impl block | Declarations |
| LC-010 | if / else | Statements |
| LC-011 | while loop | Statements |
| LC-012 | for over an array | Statements |
| LC-013 | for over an integer range | Statements |
| LC-014 | break and continue | Statements |
| LC-015 | try / catch | Statements |
| LC-016 | match with a binding pattern | Statements |
| LC-020 | scalar literals | Expressions |
| LC-022 | array literal and index read | Expressions |
| LC-023 | map literal | Expressions |
| LC-024 | conditional expression | Expressions |
| LC-025 | closure literal | Expressions |
| LC-030 | arithmetic precedence | Operators |
| LC-031 | comparison operators | Operators |
| LC-032 | boolean operators | Operators |
| LC-033 | string concatenation | Operators |
| LC-034 | compound assignment | Operators |
| LC-040 | annotated scalar types | Types |
| LC-041 | array type annotation | Types |
| LC-050 | std.math | Modules |
| LC-051 | std.strings | Modules |
| LC-042 | unknown type Char | Types |
| LC-052 | unknown stdlib function | Modules |
| LC-053 | VM-only std.http rejected by JS and native backends | Backends |
| LC-054 | cross-backend scalar arithmetic | Backends |
| LC-072 | division by zero | Operators |
| LC-060 | match expression | Expressions |
| LC-061 | tuple literal | Expressions |
| LC-062 | bitwise and | Operators |
| LC-063 | in operator | Operators |
| LC-064 | character literal | Expressions |
| LC-065 | null literal | Expressions |
| LC-066 | yield | Statements |
| LC-067 | unsafe block | Statements |
| LC-068 | safe navigation operator | Expressions |
| LC-069 | new expression | Expressions |
| LC-070 | set literal | Expressions |
| LC-071 | redeclaration in the same scope | Declarations |
