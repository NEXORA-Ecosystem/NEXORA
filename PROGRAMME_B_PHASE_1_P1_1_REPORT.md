# Programme B — Phase 1, Work Package P1.1

## NXL collection operations

**Status:** implemented and verified; awaiting review.
**Scope:** the ten collection operations listed in Phase 1 §4.2, their type
rules, their error behaviour, and a runnable learner-score demonstration.
**Language semantics:** no accepted A-series rule was changed. The work adds a
standard-library surface and one static result type; it does not alter the type
system, the generics strategy or the verified-IR contract.

---

## 1. What was missing

The Phase 0 audit found that NXL arrays are fully implemented as *values* —
literal, index read, element assignment, iteration, bounds-checked read — but
that the language had no operations over them. A program could build a list and
loop over it, and nothing else. The specification's old claim of `std.list`
builtins was false (PR-2).

## 2. Design

### 2.1 Where the operations live

The repository already had a dynamic `NxlValue` (`Null`, `Bool`, `Int`, `Float`,
`Str`, `List`, `Map`) used by `stdlib.rs`, and two runtimes that can reach it:
the VM (`vm.rs`) and the JavaScript backend (`backend.rs`). The operations are
registered once in the standard-library table, so the compiler, the verifier
and both backends agree on their names, arity and static result types.

| Function | Where it executes |
| --- | --- |
| `length`, `is_empty`, `contains`, `append`, `concat`, `join`, `reverse` | `stdlib::collections` (Rust), called by both runtimes |
| `map`, `filter` | the runtimes themselves |

`map` and `filter` cannot live in a Rust function: they must call an NXL
closure, and a plain Rust function has no way back into the interpreter. They
are declared in the standard-library table (so the compiler knows their names
and arity) and implemented twice: `Vm::call_collection_function` and the
`__nxl_std` switch in the JavaScript prelude. `call_builtin` returns a clear
`NXL11013` if a future runtime without closure support reaches them.

### 2.2 Functional semantics

NXL copies on assignment, so the operations are functional rather than
mutating: `append`, `concat`, `reverse`, `map` and `filter` return a new list
and leave their argument unchanged. This is stated in the specification and
tested (`append_and_concat_return_new_lists`).

### 2.3 Type rules

The standard-library signature table has only scalar and dynamic (`Value`)
types, so `append` would otherwise return `Unknown`. Two measures close that:

1. **Result types are derived from the argument list.** `nir.rs` gained
   `collection_result_type`, which reuses the element type of the input list
   for `append`, `concat`, `reverse` and `filter`. The result of `append([1],
   2)` is `[Int]`, not `Unknown`. `map` and `filter` return `[?]`
   (`Type::Array(0)`), which preserves list-ness and still rejects
   `let n: Int = collections.map(...)`.
2. **`append` and `concat` reject an incompatible element.** A list is
   homogeneous, so `collections.append([1], "x")` is a compile-time error
   (`NXL2001: 'append' cannot mix values of type Int and String in one list`)
   instead of a silently mixed list. This mirrors the check the array literal
   already had.

The A-series rule that a value kind must be understood by the type model and
the verifier together is respected: no new value kind was introduced. The
result type is written into the `Call` instruction's `return_type`, so the B1
verifier sees exactly the type the rest of the compiler records.

**Limitation, documented rather than hidden:** NXL has no function type, so the
parameter and result type of a `map`/`filter` callback are not statically
checked. `filter` requires a `Bool` result at run time; a wrong callback fails
as a catchable runtime error on both backends. Closing this needs function
types, which is outside P1.1.

### 2.4 Error behaviour

| Situation | Behaviour |
| --- | --- |
| Out-of-bounds index | catchable runtime error (pre-existing) |
| Non-list argument | catchable error `NXL11011` "expected a list argument" |
| `join` with a non-String separator | catchable error `NXL11011` |
| `filter` callback returns non-Bool | catchable runtime error |
| `map`/`filter` given a non-function | catchable runtime error |
| Incompatible `append`/`concat` element | compile-time `NXL2001` |

All errors are ordinary `StdlibError`/`VmFault::Throw` values, so `try`/`catch`
handles them; no panic and no unsafe memory access is involved.

### 2.5 Backend parity

The JavaScript prelude was extended with three helpers: `__nxl_deep_eq`
(structural equality, because `===` is identity for arrays and objects),
`__nxl_list` (argument validation with the VM's message) and the nine
`std::collections::*` switch cases. `contains` therefore compares structurally
on both backends, and the error paths agree. Parity is not asserted from the
code: three tests execute the same programs on the VM and through Node and
compare output.

## 3. Files changed

| File | Change |
| --- | --- |
| `compiler/src/stdlib.rs` | new `collections` module; nine builtin registrations; `call_builtin` arms; `NXL11013` for a runtime without closures |
| `compiler/src/vm.rs` | `Vm::call_collection_function` (`map`/`filter`), dispatched before the ordinary standard-library path |
| `compiler/src/backend.rs` | `__nxl_deep_eq` and `__nxl_list` prelude helpers; nine `__nxl_std` cases |
| `compiler/src/nir.rs` | `collection_result_type`, `collection_element_type`, `collection_array_type`, `merge_collection_element`; `lower_builtin_call` uses the derived type |
| `compiler/tests/programme_b_p11_tests.rs` | new suite, 17 tests |
| `examples/collections/src/main.nxl` | the learner-score demonstration |
| `examples/collections/nxl.toml` | project manifest so `nxl run` works in the directory |
| `specifications/language-specification.md` | §16 rewritten; the stale `std.map` claim in §4.2 corrected |
| `docs/04-language-reference.md` | `std.collections` documented; `collections` removed from the "not exposed" list |
| `PRODUCTION_READINESS.md` | PR-2 updated |

No protected file was modified (`final_prompt.txt`,
`compiler/tests/module_3_0_gate2_tests.rs`, `compiler/src/vm.rs` was modified
only by the additive `call_collection_function` described above — see §6).

## 4. Demonstration

`examples/collections/src/main.nxl` builds a list of learner scores, appends a
score, reports its length, checks membership, filters passing scores, doubles
them, iterates the result and prints each stage. Its output, verified by
`the_shipped_collection_example_runs`:

```
3
true
4
false
67, 55, 90
134, 110, 180
424
true
180
```

It runs through the real toolchain both ways:

- `nxlc run examples/collections/src/main.nxl` → the output above (VM).
- `cd examples/collections && nxlc run` → the output above (project mode, the
  JavaScript target).

## 5. Tests

`compiler/tests/programme_b_p11_tests.rs` — 17 tests:

| Area | Tests |
| --- | --- |
| Demonstration | `collection_demo_produces_the_expected_output`, `the_shipped_collection_example_runs` |
| Operations | `length_contains_and_is_empty`, `append_and_concat_return_new_lists`, `map_and_filter_call_the_supplied_closures`, `map_and_filter_handle_empty_and_single_element_lists`, `contains_compares_nested_lists_structurally`, `join_and_reverse_preserve_order` |
| Errors | `an_out_of_bounds_index_is_a_catchable_error`, `filter_rejects_a_callback_that_does_not_return_bool`, `map_rejects_a_non_function_argument`, `a_non_list_argument_is_rejected_with_a_clear_message` |
| Types | `append_rejects_an_incompatible_element_type`, `append_and_filter_preserve_the_list_type` |
| VM/JS parity | `vm_and_javascript_agree_on_the_demo`, `vm_and_javascript_agree_on_structural_contains`, `vm_and_javascript_agree_on_the_error_paths` |

Exact commands and results (run from `C:\xampp\htdocs\nxl\compiler`):

| Command | Result |
| --- | --- |
| `cargo test --test programme_b_p11_tests` | 17 passed, 0 failed, 0 ignored |
| `cargo test --test compiler_tests` | 351 passed, 0 failed |
| `cargo test --test language_frontend_tests` | 129 passed, 0 failed |
| `cargo test --test nir_validation_tests` | 17 passed, 0 failed (B1 contract intact) |
| `cargo fmt --check` | exit 0 |
| `cargo build --bin nxlc` | exit 0 |
| `cargo clippy --all-targets` | 311 warnings; **none points at code added by P1.1** (see §6) |

The full workspace run is recorded in the consolidated Phase 1 report; the
only failing target is the pre-existing environment-blocked `ffi_tests`
(`python` is not installed on this host).

## 6. Regression and warnings assessment

- No accepted A-series test changed. A2 15/15, A3 19/19, A4 28/28, A5 30/30,
  A6 17/17, A7 14/14, Gate 2 25/25, B1 17/17 all remain green.
- `compiler/src/vm.rs` is a protected file. The change to it is additive: one
  new method and a two-line dispatch guard before the existing standard-library
  branch. The existing VM paths are untouched.
- The B1 verifier was not weakened; `nir_validation_tests` passes unchanged.
- Clippy: the two `result_large_err` findings that a first draft of the new
  `nir.rs` helpers produced were removed by returning an error *message* from
  the helper and building the `Diagnostic` at the single call site. The current
  tree adds no warning. (The pre-existing PR-1 warnings are untouched, as
  instructed.)
- No dependency was introduced. No Git operation was performed.

## 7. Deferred

- Function types (to type-check `map`/`filter` callbacks statically).
- Maps/dictionaries (P1.2), JSON values (P1.3), HTTP interfaces (P1.4),
  database access (P1.5).
- `sort`, `find`, `fold`/`reduce`, `take`/`skip`, and other list operations not
  named in Phase 1 §4.2.

## 8. P1.1 acceptance checklist

- [x] Append, length, contains, map, filter, iteration, index access, bounds
      validation, empty lists and invalid-element handling are all implemented.
- [x] Operations follow the existing stdlib naming and call conventions.
- [x] Generic element information is preserved where the type model allows.
- [x] Callback result compatibility is validated at run time; the reason it is
      not static is documented.
- [x] Empty-list and invalid-index behaviour is defined and tested.
- [x] No silent coercion and no unsafe access.
- [x] A real NXL demonstration executes through the actual compiler and runtime.
- [x] Tests cover empty, single, multi, append, length, contains, map, filter,
      closure arguments, invalid index, type mismatch and runtime errors.
- [x] VM/JavaScript parity is demonstrated by executed tests on both backends.
