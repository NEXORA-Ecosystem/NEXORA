# Programme B — Phase 1, Work Package P1.3

## NXL JSON values

**Status:** implemented and verified; awaiting review.
**Scope:** JSON values and serialization: `std::json::parse` and
`std::json::stringify`, reachable from NXL programs on both the VM and the
JavaScript backend, with a runnable demonstration.
**Language semantics:** no accepted A-series rule was changed. No new type
kind was introduced: JSON objects are maps and JSON arrays are lists, so a
parsed document is an ordinary value for the `std.collections` operations.
The work also repaired the JSON parser's own defects (see §2.4), which were
real bugs rather than accepted behaviour.

---

## 1. What was missing

The Phase 0 audit found that no NXL program could parse or emit JSON:
`serde_json` was Rust-side only, `std.json` was absent from the NXL builtin
surface, and the JSON module that existed inside `stdlib.rs` was not
reachable from NXL code. The specification and the language reference both
listed `json` under "not yet exposed as builtins", and PR-3 was open because
an NXL-authored response could not carry structured data.

## 2. Design

### 2.1 Where the operations live

| Function | Signature | Where it executes |
|---|---|---|
| `parse(text)` | `(String) -> Value` | `stdlib::json` (Rust), called by both runtimes |
| `stringify(value)` | `(Value) -> String` | same |

Both are registered once in the standard-library table, so the compiler, the
verifier and both backends agree on name, arity and static result type.
`stringify` returns `String`; `parse` returns the dynamic `Value` type, which
is assignable to any annotation (`Map<String, Int>`, `[Int]`, `String`), so a
JSON document flows into an annotated binding without casts.

### 2.2 JSON values *are* maps and lists

JSON objects map onto `Map` and JSON arrays onto arrays — the two value
kinds P1.2 and P1.1 made real. A parsed document therefore works with every
map and list operation (`collections.get`, `contains_key`, `keys`, `values`,
`for key in value`, indexing, `length`), round-trips through
`std::json::stringify` preserving key order, and can be read with a dynamic
member read (`value.name`), like any map.

Numbers that fit in `Int` parse as `Int`; other numbers parse as `Float`.
JSON object keys are strings, so a document round-trips as our
String-keyed maps. NaN and infinite `Float`s are not valid JSON and
serialise as `null`.

### 2.3 VM and JavaScript parity

The JavaScript prelude gained four helpers (`__nxl_json_to_value`,
`__nxl_json_from_value`, `__nxl_json_parse`, `__nxl_json_stringify`) plus
two `__nxl_std` cases. `Map` values round-trip through native
`Map`/`Object` in insertion order (JSON integer-like object keys are the one
documented ordering edge, inherited from the JavaScript runtime). Parity is
demonstrated by executed tests on both backends, not asserted from the code.

**Parity limitation, documented rather than hidden:** `1.0 == 1` remains
different between the runtimes (the VM distinguishes Int and Float by tag;
JavaScript cannot). This is pre-existing, unchanged by this work, and not
claimed as JSON parity.

### 2.4 The JSON parser's own defects were repaired

The internal parser that pre-existed this package was reachable only from
Rust tests, but making it the `std::json` implementation would have shipped
three defects:

1. A multi-byte character advanced the parser by **one byte** instead of its
   UTF-8 length, so `{"text":"é"}` panicked on the next byte. Fixed by
   advancing by `len_utf8()`.
2. `true`/`false`/`null` were accepted without checking (`nul` parsed as
   Null, `treu` as Bool(true)). Fixed by matching the full literal.
3. Escapes supported only `\"`, `\\`, `\n`, `\r` and `\t`, so any JSON
   containing `\uXXXX`, `\/`, `\b` or `\f` was rejected; surrogate pairs
   were unsupported. Fixed by a full escape table with UTF-16 surrogate-pair
   decoding, and by rejecting lone surrogates.
4. Trailing garbage after the value was silently ignored (`{} {}` parsed
   successfully). Fixed by requiring the whole input to be consumed.

Existing Rust tests (`stdlib_json_*` in `compiler_tests.rs`) pass unchanged;
they did not pin any of the defects. The escape handling in the serializer
was also completed (`\b`, `\f`, control characters below `0x20` now escape as
`\u00XX`).

## 3. Files changed

| File | Change |
|---|---|
| `compiler/src/stdlib.rs` | `json` module repaired (§2.4); two builtin registrations (`std::json::parse`, `std::json::stringify`); two `call_builtin` arms |
| `compiler/src/backend.rs` | four `std::json` prelude helpers; two `__nxl_std` cases |
| `compiler/tests/programme_b_p13_tests.rs` | new suite, 24 tests |
| `examples/json/src/main.nxl` | the learner-data demonstration |
| `examples/json/nxl.toml` | project manifest so `nxl run` works in the directory |
| `specifications/language-specification.md` | §4.2 map status corrected (P1.2 missed it); new §16.2 "JSON values" |
| `docs/04-language-reference.md` | `std.json` documented (2 functions); status line; `json` removed from the not-exposed list; tests reference |
| `docs/26-diagnostics.md` | subsystem range note mentions `NXL11006` |
| `PRODUCTION_READINESS.md` | PR-3 updated (P1.3 complete; P1.4/P1.5 remain) |

No protected file was modified. `final_prompt.txt` is untouched;
`compiler/src/vm.rs` was not modified in this package at all.

## 4. Demonstration

`examples/json/src/main.nxl` parses a learner-record JSON string, prints it
compactly, round-trips an array and `null`, reads one field via
`collections.get`, reports an array's length, and iterates the top-level
keys. Its output, verified by `the_shipped_json_example_runs`:

```
{"name":"nexora","version":1,"active":true,"scores":[41,67],"nested":{"role":"dev"}}
[1,2,3]
null
nexora
3
name
version
active
scores
nested
```

It runs through the real toolchain both ways:

- `nxlc run examples/json/src/main.nxl` → the output above (VM).
- `cd examples/json && nxlc run` → the output above (project mode, the
  JavaScript target).

## 5. Tests

`compiler/tests/programme_b_p13_tests.rs` — 24 tests:

| Area | Tests |
|---|---|
| Demonstration | `json_demo_produces_the_expected_output`, `the_shipped_json_example_runs` |
| Serialization | `stringify_escapes_quotes_backslashes_and_control`, `stringify_preserves_insertion_order`, `stringify_of_nan_and_infinity_is_null`, `stringify_of_a_list_uses_compact_json` |
| Parsing | `parse_round_trips_a_nested_value`, `parse_converts_a_string_with_surrogate_pairs_and_multibyte_characters`, `parse_rejects_an_escaped_lone_surrogate`, `parse_handles_multibyte_strings_without_crashing`, `parse_rejects_invalid_json`, `parse_rejects_trailing_data`, `parsed_json_distinguishes_int_and_float`, `parsed_json_is_a_map_for_the_map_operators`, `parsed_json_prints_like_a_map`, `nested_null_and_bool_survive_a_round_trip`, `empty_json_values_round_trip` |
| Errors/Types | `missing_key_in_json_lookup_is_a_catchable_error`, `a_non_string_argument_to_parse_is_rejected`, `invalid_json_is_a_catchable_error`, `json_values_flow_into_annotated_map_and_list_bindings` |
| VM/JS parity | `vm_and_javascript_agree_on_the_demo`, `vm_and_javascript_agree_on_nested_json`, `vm_and_javascript_agree_on_the_error_paths` |

Exact commands and results (run from `C:\xampp\htdocs\nxl\compiler`):

| Command | Result |
|---|---|
| `cargo test --test programme_b_p13_tests` | 24 passed, 0 failed, 0 ignored |
| `cargo test --test compiler_tests` | 351 passed, 0 failed |
| `cargo test --test language_frontend_tests` | 129 passed, 0 failed |
| `cargo test --test programme_b_p11_tests` | 17 passed, 0 failed |
| `cargo test --test programme_b_p12_tests` | 23 passed, 0 failed |
| `cargo fmt --check` | exit 0 |
| `cargo build --bin nxlc` | exit 0 |
| `cargo clippy --all-targets` | 311 warnings (P1.2 reported 310; the difference is one pre-existing `result_large_err` diagnostic appearing and disappearing across clippy runs, not a new lint); **no warning points at code added by P1.3** |

The full workspace run is recorded in the consolidated Phase 1 report. This
package's full run (`cargo test --no-fail-fast`) executed all 46 green
targets — 1250 passed in those targets — and stopped at the empty doc-test
target when the 30-minute wrapper timeout elapsed; `cargo test --doc` was run
separately afterwards (0 tests, ok). The only failing target is the
pre-existing environment-blocked `ffi_tests` (`python` is not installed;
`guest_error_propagates` and `python_bridge_calls_functions` cannot run).
`http_tests` and `nls_tests` passed 16/16 and 20/20.

## 6. Regression and warnings assessment

- No A-series, Gate 2 or B1 test was changed, added or weakened. A2 15/15,
  A3 19/19, A4 28/28, A5 30/30, A6 17/17, A7 14/14, Gate 2 25/25, B1 17/17,
  p1.1 17/17, p1.2 23/23 all remain green; the JSON round-trip work did not
  touch the IR, the verifier or the type system.
- The JSON parser repairs change no accepted behaviour: the module was
  reachable only from Rust tests, which pass unchanged, and no NXL program
  could reach it before this package.
- The B1 verifier was not weakened; no `nir_validation_tests` behaviour
  changed.
- Clippy: no warning points at this package's code; PR-1's backlog is
  untouched, as instructed.
- No dependency was introduced. No Git operation was performed.

## 7. Deferred

- Request/response values over the NUF bridge (P1.4); database access (P1.5).
- A heterogeneous or `Json` value type that would let a JSON document flow
  *into* a struct without member reads; today a document is a map read by
  the map operations.
- The JSON integer-like object key ordering edge on the JavaScript target
  (inherited from `JSON.parse`); object key order is preserved for all other
  keys on both backends.

## 8. P1.3 acceptance checklist

- [x] `std::json::parse` and `std::json::stringify` are real builtins,
      registered once, on both the VM and the JavaScript backend.
- [x] JSON values are maps and lists; they work with every map and list
      operation and with a dynamic member read.
- [x] Invalid JSON and trailing data are catchable errors (`NXL11006`).
- [x] Numbers round-trip as `Int` when they fit, otherwise `Float`; NaN and
      infinity serialise as `null`.
- [x] The pre-existing parser defects (multi-byte panic, unchecked literals,
      unsupported escapes, trailing garbage) are repaired and have tests.
- [x] Object key order is preserved on parse and stringify on both backends.
- [x] No new type kind, no untyped hole, no changed verifier rule.
- [x] A real NXL demonstration executes through the actual compiler and
      runtime on both the VM and the JavaScript target.
- [x] VM/JavaScript parity is demonstrated by executed tests.
- [x] The A-series, Gate 2, B1 and P1.1/P1.2 suites remain green.
