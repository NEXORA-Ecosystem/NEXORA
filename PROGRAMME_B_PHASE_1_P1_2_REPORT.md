# Programme B — Phase 1, Work Package P1.2

## NXL maps

**Status:** implemented and verified; awaiting review.
**Scope:** String-keyed maps: literals, the `Map<K, V>` type, the map
operations, key iteration, order-independent equality, and a runnable
learner-score demonstration.
**Language semantics:** no accepted A-series rule was changed. The work adds
one value kind that the type model and the verifier already understood
structurally (`Type::Map` existed as an annotation identity) and extends the
verified-IR contract to cover the new value with no new instruction and no
weakened verification.

---

## 1. What was missing

The Phase 0 audit found that NXL had a `Type::Map` representation that only an
annotation could produce, a dynamic `NxlValue::Map` that only the JSON parser
and the HTTP client could produce, and no way to write, build or read a map
from an NXL program. A `{ "key": value }` literal parsed successfully and then
failed in the lowerer with `NXL2007`. The specification and the language
reference both said as much. There was no map type the compiler could check,
no map operation, and no `for` iteration over keys.

## 2. Design

### 2.1 A value kind the type model and verifier both understand

`Type::Map(TypeId)` was already a structural identity (a fingerprint of its
written arguments, `Map<String, Int>` → `structural_identity(MAP_ID_TAG,
fingerprint)`) but nothing recorded what those arguments were. The work adds:

- `map_arguments: HashMap<TypeId, (Type, Type)>` — a side table keyed by the
  map identity, recording the concrete key and value types. This is how
  `get` returns `Int` rather than `Unknown`, how `describe_type` renders
  `Map<String, Int>`, and how the `Map(0)` wildcard (an empty literal, an
  untyped `empty_map()`) unifies with any map type, exactly as `Array(0)` is
  the wildcard for lists.
- `map_identity(key, value)` — the same identity the annotation resolver
  computes, so a literal `{ "a": 1 }` and a written `Map<String, Int>` share
  one type and compare equal.
- The `Map(0)` case in `unify_inferred_types` and `types_compatible`, next
  to the existing `Array(0)` cases.
- `Type::Map` handling in `register_annotation_type`,
  `register_type_identities`, `type_contains_reference`, `describe_type` and
  `type_to_annotation`.

No new `Type` variant and no new NIR instruction were introduced. A map
literal lowers to `std::collections::empty_map()` followed by one
`std::collections::insert` call per entry, so the B1 verifier sees an ordinary
`Call` sequence and its exhaustive instruction matching is untouched.

### 2.2 The map operations live in the standard-library table

| Function | Signature | Where it executes |
|---|---|---|
| `empty_map()` | `() -> Value` | `stdlib::collections` (Rust), via both runtimes |
| `insert(map, key, value)` | `(Value, String, Value) -> Value` | same |
| `get(map, key)` | `(Value, String) -> Value` | same |
| `get_or(map, key, fallback)` | `(Value, String, Value) -> Value` | same |
| `contains_key(map, key)` | `(Value, String) -> Bool` | same |
| `remove(map, key)` | `(Value, String) -> Value` | same |
| `keys(map)` | `(Value) -> Value` | same |
| `values(map)` | `(Value) -> Value` | same |

`length` and `is_empty` now accept either a list or a map. All eight
operations are declared in the one table so arity, naming and the static
result type are the single source shared by the compiler, the verifier, the
VM and the JavaScript prelude. The operations are functional, matching the
list operations: `insert` and `remove` return a new map and leave their
argument unchanged. `insert` is add-or-replace; `remove` on a missing key is
a no-op.

### 2.3 Type rules

1. **`Map<String, V>` is inferred from the literal.** `{ "a": 1 }` has type
   `Map<String, Int>`; `let m: Map<String, Int> = { "a": 1 };` compiles;
   `Map<String, String>` does not.
2. **Map values are homogeneous.** Two different concrete value types in one
   literal, or an `insert` value that cannot join the map's value type, is a
   compile-time error (`NXL2001`), exactly like the documented array rule.
   The diagnostic reuses the list message with "in one collection".
3. **Keys must be strings.** A non-String literal key, or a statically-known
   non-String key passed to `get`/`get_or`/`contains_key`/`remove`/`insert`,
   is a compile-time error (`NXL2001`). `describe_type` names the offending
   type.
4. **Duplicate literal keys are a compile-time error** (`NXL2001`). A
   duplicate *computed* key is only known at run time; the later entry wins
   (add-or-replace).
5. **`get` returns the map's value type.** `let n: Int =
   collections.get(map, "k")` checks; `let n: String = ..` does not.
   `get_or` unifies the fallback with the map's value type.
6. **`keys(map)` returns `[String]`, `values(map)` returns `[V]`.**

### 2.4 Error behaviour

| Situation | Behaviour |
|---|---|
| `get` on a missing key | catchable error `NXL11018`, message `key '<name>' not found in map` |
| `get_or` on a missing key | returns the fallback; never raises |
| non-map argument to a map operation | catchable error `NXL11011` |
| non-String lookup key at run time | catchable error `NXL11011` |
| non-String key where statically known | compile-time `NXL2001` |
| duplicate literal key | compile-time `NXL2001` |
| mixed value types in a literal | compile-time `NXL2001` |
| incompatible `insert` value | compile-time `NXL2001` |

`NXL11018` is the only new code in the `NXL1xxxx` subsystem; it is recorded in
`docs/26-diagnostics.md`. No existing code was redefined. All map errors are
ordinary `StdlibError`/`VmFault::Throw` values, so `try`/`catch` handles them;
no panic and no unsafe access is involved.

### 2.5 Equality and iteration

- Map equality is **order-independent**: two maps with the same keys and
  equal values are equal. This is a new VM rule (`Value::Map`, compared by
  content) and a new JS rule (`__nxl_deep_eq` gains a `Map` branch).
- The JavaScript backend gained `__nxl_eq`, which routes `Array` and `Map`
  operands through `__nxl_deep_eq` and everything else through strict `===`,
  and now lowers `==`/`!=` through it. This closes a pre-existing JS gap for
  array equality too; other values (numbers, strings, booleans, tasks,
  channels) keep their JavaScript identity semantics, and the VM keeps its
  own, so the change can only improve composite-value parity.
- `for key in map` iterates the keys in insertion order on both backends.
- `print` of a map renders `Map { k: v, ... }` on both backends (an empty
  map renders `Map {  }`, matching the existing empty-object convention).

### 2.6 Backend parity

The JavaScript prelude was extended with `__nxl_map` (argument validation with
the VM's message), `__nxl_size` (backs `length`/`is_empty` for both list and
map), the `__nxl_deep_eq` Map branch, `__nxl_iter` (keys of a Map),
`__nxl_field` (`r.status` member reads on a map work), `__nxl_show`
(`Map { … }`), `__nxl_typename` (`"Map"`) and eight `__nxl_std` cases.
`__nxl_show` also returns `v.message` for `Error` values, so a thrown map
error prints the same as the VM's thrown string. Parity is demonstrated by
three executed tests, not asserted from the code.

**Parity limitation, documented rather than hidden:** `1 == 1.0` remains
different between the runtimes (the VM distinguishes Int and Float by tag;
JavaScript cannot). This is pre-existing, is unchanged by this work, and is
not claimed as map parity.

## 3. Files changed

| File | Change |
|---|---|
| `compiler/src/stdlib.rs` | map operations in `collections`; eight builtin registrations; `call_builtin` arms; `length`/`is_empty` accept maps |
| `compiler/src/vm.rs` | additive `Value::Map`; `maps_equal` used by both `==` and `PartialEq`; `type_name_of` ("Map"); `Display`; `IterNext` yields keys; `GetField` reads map entries; `value_to_nxl`/`nxl_to_value` convert `NxlValue::Map`; map `==`/`!=` in `eval_binary` |
| `compiler/src/backend.rs` | prelude helpers (`__nxl_map`, `__nxl_size`, `__nxl_eq`); `__nxl_deep_eq` Map branch; `__nxl_iter`, `__nxl_show`, `__nxl_typename`, `__nxl_field` updated; eight `__nxl_std` cases; `==`/`!=` lowered through `__nxl_eq` |
| `compiler/src/nir.rs` | `map_arguments`, `map_identity`, `map_type_for_value`, `map_value_type`, `map_type_of`, `check_map_key`, `emit_builtin_instruction`; map result types in `collection_result_type`; map literal lowering; `Type::Map` in registration, identity, description and reference tracking |
| `compiler/tests/programme_b_p12_tests.rs` | new suite, 23 tests |
| `compiler/tests/type_system_baseline_tests.rs` | the pinned "map literal is NXL2007" assertion now asserts a map literal compiles; the set-literal pin is unchanged |
| `compiler/tests/module_3_1_a5_tests.rs` | same update to the accepted boundary pin |
| `compiler/tests/module_3_1_a7_tests.rs` | same update to the accepted boundary pin (map literal removed from the deferred list; a positive compile assertion added) |
| `examples/maps/src/main.nxl` | the learner-score demonstration |
| `examples/maps/nxl.toml` | project manifest so `nxl run` works in the directory |
| `specifications/language-specification.md` | §16 gains "16.1 Maps"; the collection-types list now reports maps as Implemented; `length`/`is_empty` documented as list-or-map |
| `docs/04-language-reference.md` | `std.collections` documented with 17 functions and map semantics |
| `docs/26-diagnostics.md` | subsystem range `NXL11001`–`NXL11018` |
| `PRODUCTION_READINESS.md` | PR-2 and PR-3 updated; parser status row updated |

No protected file was modified. `final_prompt.txt` is untouched;
`compiler/src/vm.rs` is modified only additively (§6).

## 4. Demonstration

`examples/maps/src/main.nxl` builds a map of learner scores, reports its
length, reads one value, checks membership, inserts a new entry (returning a
new map), iterates the keys, and prints the keys and values. Its output,
verified by `the_shipped_map_example_runs`:

```
3
67
true
4
3
90
ada
grace
alan
edsger
[ada, grace, alan, edsger]
[41, 67, 55, 90]
```

It runs through the real toolchain both ways:

- `nxlc run examples/maps/src/main.nxl` → the output above (VM).
- `cd examples/maps && nxlc run` → the output above (project mode, the
  JavaScript target).

## 5. Tests

`compiler/tests/programme_b_p12_tests.rs` — 23 tests:

| Area | Tests |
|---|---|
| Demonstration | `map_demo_produces_the_expected_output`, `the_shipped_map_example_runs` |
| Operations | `empty_and_literal_maps_report_their_size`, `get_get_or_contains_key_and_remove`, `insert_adds_or_replaces_in_place`, `removing_a_missing_key_is_a_no_op`, `for_in_a_map_yields_its_keys`, `map_equality_is_order_independent`, `nested_maps_are_maps_all_the_way_down` |
| Errors | `a_missing_key_is_a_catchable_error`, `get_or_never_raises_for_a_missing_key`, `a_non_string_key_is_a_type_error`, `a_duplicate_literal_key_is_a_type_error`, `a_mixed_value_literal_is_a_type_error`, `insert_rejects_an_incompatible_value_type`, `a_non_string_lookup_key_is_a_type_error`, `a_non_map_argument_is_rejected_with_a_clear_message` |
| Types | `map_types_are_preserved_and_checked`, `get_returns_the_map_value_type`, `the_empty_map_is_assignable_to_any_map_type` |
| VM/JS parity | `vm_and_javascript_agree_on_the_demo`, `vm_and_javascript_agree_on_map_equality_and_iteration`, `vm_and_javascript_agree_on_the_error_paths` |

Exact commands and results (run from `C:\xampp\htdocs\nxl\compiler`, exit codes
read from the shell wrapper; the `NativeCommandError` banner on some lines is
PowerShell echoing cargo's stderr, not a failure):

| Command | Result |
|---|---|
| `cargo test --test programme_b_p12_tests` | 23 passed, 0 failed, 0 ignored |
| `cargo test --test type_system_baseline_tests` | 35 passed, 0 failed |
| `cargo test --test module_3_1_a5_tests` | 30 passed, 0 failed |
| `cargo test --test module_3_1_a7_tests` | 14 passed, 0 failed |
| `cargo test --test compiler_tests` | 351 passed, 0 failed |
| `cargo test --test language_frontend_tests` | 129 passed, 0 failed |
| `cargo test --test http_tests` | 16 passed, 0 failed |
| `cargo test --test nir_validation_tests` | 17 passed, 0 failed (B1 contract intact) |
| `cargo test --no-fail-fast` | 46 targets green; 1226 passed in those targets; exit 1 from `ffi_tests` only |
| `cargo fmt --check` | exit 0 |
| `cargo build --bin nxlc` | exit 0 |
| `cargo clippy --all-targets` | 310 warnings (P1.1 reported 311); **no warning points at code added by P1.2** |

The `ffi_tests` failures are unchanged and environment-blocked: `python` is
not installed on this host, so `guest_error_propagates` and
`python_bridge_calls_functions` cannot run. They are reported as failures, not
as passes. The two historically flaky targets (`http_tests`, `nls_tests`)
passed 16/16 and 20/20.

## 6. Regression and warnings assessment

- **Three accepted boundary pins were updated, disclosed.** The A5, A7 and
  type-system-baseline suites pinned the old documented refusal of map
  literals (`NXL2007`). P1.2 lowers them, so those three assertions now pin
  the new behaviour: a map literal compiles. The set-literal and
  tuple-literal pins are unchanged, and no A-series semantic rule, overload
  rule, ownership rule or verifier rule was altered. This is the same kind of
  documented boundary move that the A-series uses when a deferred form is
  implemented.
- No accepted A-series *semantic* test changed behaviour. A2 15/15, A3 19/19,
  A4 28/28, A5 30/30, A6 17/17, A7 14/14, Gate 2 25/25, B1 17/17 all remain
  green.
- `compiler/src/vm.rs` is a protected file. The change to it is additive: one
  new `Value` variant, one new helper (`maps_equal`) that both equality paths
  now share, and per-operation arms (`IterNext`, `GetField`, `eval_binary`,
  type-name/display/conversion). No existing arm was removed. The map
  literal does not introduce a new opcode.
- The B1 verifier was not weakened, and no existing verifier match arm was
  touched. `nir_validation_tests` passes unchanged.
- The JavaScript backend change can only improve composite-value equality
  (arrays compare structurally where they previously compared by identity in
  JS); numbers, strings and booleans keep `===`/`!==`.
- Clippy: 310 warnings, none from P1.2 code. PR-1's `result_large_err`
  findings remain untouched, as instructed.
- No dependency was introduced. No Git operation was performed.

## 7. Deferred

- JSON values and the `std::json` NXL surface (P1.3).
- The HTTP request/response bridge over `nuf.rs` (P1.4); the database bridge
  over `ndb.rs` (P1.5).
- Sets and tuples, and `{ "a": 1 }`-style literals with heterogeneous values
  (there is no union type yet; the literal requires homogeneous values).
- Heterogeneous maps in generic substitution, and map field-write syntax
  (`m.key = v`); maps are manipulated with the builtin operations.
- The static type of a map parameter of a generic function remains the map
  identity fingerprint; recovering its key/value arguments relies on the
  recorded written annotation, as it does for `Instance`.

## 8. P1.2 acceptance checklist

- [x] Map literals parse and lower, with or without entries.
- [x] A map's static type is inferred (`{ "a": 1 }` is `Map<String, Int>`) and
      checked against written `Map<String, Int>` annotations; the empty
      literal/ `empty_map()` is the `Map(0)` wildcard.
- [x] Keys are validated as strings (statically and at run time); duplicates
      are a compile-time error; values must be homogeneous.
- [x] `get`/`get_or`/`contains_key`/`remove`/`keys`/`values`/`insert`/`empty_map`
      are implemented on both backends, with `NXL11018` for a missing key and
      `NXL11011` for wrong arguments.
- [x] `for key in map` iterates keys on both backends.
- [x] Map equality is order-independent on both backends.
- [x] Maps compose: nested maps, maps inside lists, maps as function arguments.
- [x] No untyped holes: `Type::Map`, the verifier, the runtimes and the JS
      emitter all agree on the value kind; no new instruction, no weakened
      verification.
- [x] A real NXL demonstration executes through the actual compiler and runtime
      on both the VM and the JavaScript target.
- [x] VM/JavaScript parity is demonstrated by executed tests.
- [x] A-series and B1 suites remain green; the three boundary pins that pinned
      the old refusal were updated and are disclosed, not deleted.
