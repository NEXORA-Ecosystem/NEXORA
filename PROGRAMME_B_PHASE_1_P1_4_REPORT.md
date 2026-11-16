# Programme B — Phase 1, Work Package P1.4

## NXL request and response values over the NUF framework

**Status:** implemented and verified; awaiting review.
**Scope:** NXL-visible request and response values for the NUF web
framework: building a request, inspecting it, building a response with a
status code and a custom header — enough for an NXL-authored JSON API.
**Language semantics:** no accepted A-series rule was changed. No new type
kind was introduced: requests and responses are ordinary maps, so they
compose with the `std.collections` operations and with a dynamic member
read. Nothing in this package performs network I/O.

---

## 1. What was missing

The Phase 0 audit found that the web framework (routing, middleware,
sessions, WebSockets, JSON/status/headers, OpenAPI) is implemented in Rust
(`nuf.rs`, `web.rs`), and that NXL has no request or response values it can
build, inspect or return. An NXL program could not express `status`,
`body`, `headers`, `method`, `path`, `query`, `cookies`, or a JSON body. The
Phase 1 acceptance criterion is an NXL program that builds a JSON response
with a status code and a header; before this package there was nothing to
build it with.

## 2. Design

### 2.1 The missing value is a representation, not a type

P1.2 made maps real, and P1.3 made JSON real, and a request/response is a
JSON-like value: `{ method, path, query, headers, cookies, body }` and
`{ status, body, headers }`. P1.4 adds **one** `std::nuf` module that lets
NXL programs build and read exactly these maps. No new value kind, no new
instruction, no new type system rule. A response map is the same shape
`std::http` already returns, so the HTTP client path and the framework path
agree on the representation, and `std::http::header` works on any response.

| Function | Signature | Behaviour |
|---|---|---|
| `std::nuf::request(method, path)` | `(String, String) -> Value` | a fresh request with empty `query`/`headers`/`cookies`/`body` |
| `std::nuf::with_query(request, name, value)` | `(Value, String, String) -> Value` | a new request with the parameter set |
| `std::nuf::with_body(request, body)` | `(Value, String) -> Value` | a new request with the body set |
| `std::nuf::with_cookie(request, name, value)` | `(Value, String, String) -> Value` | a new request with the cookie set |
| `std::nuf::with_header(value, name, value)` | `(Value, String, String) -> Value` | a new request **or** response with the header set; case-insensitive replace |
| `std::nuf::response(status, body)` | `(Int, String) -> Value` | text/plain response with `Content-Type: text/plain; charset=utf-8` |
| `std::nuf::json_response(status, value)` | `(Int, Value) -> Value` | compact JSON body, `Content-Type: application/json; charset=utf-8` |
| `std::nuf::error_response(status, message)` | `(Int, String) -> Value` | JSON `{"error": message}` body |
| `std::nuf::redirect(path)` | `(String) -> Value` | 302 with a `Location` header |
| `std::nuf::header(value, name)` | `(Value, String) -> String` | case-insensitive lookup; missing is catchable |
| `std::nuf::query(request, name)` | `(Value, String) -> String` | case-insensitive lookup; missing is catchable |
| `std::nuf::cookie(request, name)` | `(Value, String) -> String` | case-insensitive lookup; missing is catchable |
| `std::nuf::json_body(request)` | `(Value) -> Value` | the body parsed as JSON; invalid is catchable |

### 2.2 Operations are functional and pure

Like the list and map operations, everything returns a new map; the
argument is never mutated. There is no network I/O anywhere in the module,
which is why it is **not** VM-only: the JavaScript backend implements the
same 13 functions over native `Map`, and the two backends are demonstrated
to agree on output by executed tests. A blocking socket call has to stay
VM-only; a data transform does not.

### 2.3 Error behaviour

| Situation | Behaviour |
|---|---|
| `header`/`query`/`cookie` for an absent key | catchable error `NXL11012` (`'header'/'query parameter'/'cookie' 'name' not present`) |
| non-map argument | catchable error `NXL11011` |
| non-integer status | catchable error `NXL11011` |
| body that is not valid JSON (`json_body`) | catchable error `NXL11006` (via the P1.3 parser) |
| `with_header` replaces, never appends | a header is one slot; lookups stay unambiguous |
| the JSON body | `error_response` produces `{"error": message}`; `json_response(status, value)` serialises `value` compactly |

No new diagnostic code was needed; the module reuses `NXL11006`,
`NXL11011` and `NXL11012`, and is documented in `docs/26-diagnostics.md`'s
existing ranges. All errors are ordinary `StdlibError`/`VmFault::Throw`
values, so `try`/`catch` handles them; no panic and no unsafe access is
involved.

### 2.4 Backend parity

The JavaScript prelude gained three helper groups (`__nxl_nuf_with` for
case-insensitive submap replacement, `__nxl_nuf_base` for response
construction, `__nxl_nuf_lookup` for case-insensitive lookup) and the 13
`__nxl_std` cases. A JS `Map` replaces a VM map one-for-one; header
replacement and lookup are case-insensitive in both; `json_body` routes
through the same `__nxl_json_parse` the `std::json` module uses. Parity is
demonstrated by three executed parity tests, not asserted from the code.

## 3. Files changed

| File | Change |
|---|---|
| `compiler/src/stdlib.rs` | new `nuf` module (request/response transforms); module registration (`StdlibModule::Nuf`, `std::nuf`/`nuf`); 13 builtin registrations; 13 `call_builtin` arms; status reads via `as_int` |
| `compiler/src/backend.rs` | prelude helpers `__nxl_nuf_with`, `__nxl_nuf_base`, `__nxl_nuf_lookup`; 13 `__nxl_std` cases |
| `compiler/tests/programme_b_p14_tests.rs` | new suite, 23 tests |
| `compiler/tests/compiler_tests.rs` | `stdlib_all_modules_count` 16 → 17; `stdlib_module_implemented_flag` gains `Nuf` |
| `examples/http_response/src/main.nxl` | the learner-data JSON API demonstration |
| `examples/http_response/nxl.toml` | project manifest so `nxl run` works in the directory |
| `specifications/language-specification.md` | new §16.3 "HTTP request and response values" |
| `docs/04-language-reference.md` | `std::nuf` documented (13 functions); status line; tests reference |
| `PRODUCTION_READINESS.md` | PR-3 updated (P1.4 complete; P1.5 remains) |
| `docs/26-diagnostics.md` | unchanged; existing `NXL1xxxx` ranges reused |

No protected file was modified. `final_prompt.txt` is untouched;
`compiler/src/vm.rs` was not modified in this package at all.

## 4. Demonstration

`examples/http_response/src/main.nxl` plays both sides of a JSON API call:
a client posts `{"name":"ada"}` to `POST /learners?include=scores`, the
"handler" reads the query parameter and the JSON body, builds a
`201 Created` response, attaches `X-Powered-By: nexora`, and prints the
status, the body, the Content-Type and its own custom header, then proves a
missing header is catchable. Its output, verified by
`the_shipped_http_response_example_runs`:

```
scores
201
{"name":"ada"}
application/json; charset=utf-8
nexora
caught
```

It runs through the real toolchain both ways:

- `nxlc run examples/http_response/src/main.nxl` → the output above (VM).
- `cd examples/http_response && nxlc run` → the output above (project mode,
  the JavaScript target).

## 5. Tests

`compiler/tests/programme_b_p14_tests.rs` — 23 tests:

| Area | Tests |
|---|---|
| Demonstration | `nuf_demo_produces_the_expected_output`, `the_shipped_http_response_example_runs` |
| Request building | `a_request_has_the_expected_shape`, `with_body_with_query_and_with_cookie_build_new_values`, `with_query_replaces_an_existing_parameter`, `with_header_replaces_an_existing_header_case_insensitively` |
| Response building | `a_text_response_sets_status_and_a_text_plain_content_type`, `a_json_response_serialises_the_value_and_sets_a_json_content_type`, `an_error_response_carries_a_json_error_body`, `a_redirect_response_is_302_with_a_location_header` |
| Readers/errors | `header_lookups_are_case_insensitive`, `a_missing_header_is_a_catchable_error`, `a_missing_query_parameter_is_a_catchable_error`, `a_missing_cookie_is_a_catchable_error`, `json_body_parses_an_invalid_body_as_a_catchable_error`, `json_body_round_trips_a_posted_document`, `a_non_map_argument_is_rejected_with_a_clear_message`, `a_non_integer_status_is_rejected` |
| Interop/Types | `nuf_values_are_ordinary_maps`, `nuf_values_flow_into_annotated_map_bindings` |
| VM/JS parity | `vm_and_javascript_agree_on_the_demo`, `vm_and_javascript_agree_on_response_construction`, `vm_and_javascript_agree_on_the_error_paths` |

Exact commands and results (run from `C:\xampp\htdocs\nxl\compiler`):

| Command | Result |
|---|---|
| `cargo test --test programme_b_p14_tests` | 23 passed, 0 failed, 0 ignored |
| `cargo test --test compiler_tests` | 351 passed, 0 failed (module table updated from 16 to 17) |
| `cargo test --test language_frontend_tests` | 129 passed, 0 failed |
| `cargo test --test nir_validation_tests` | 17 passed, 0 failed (B1 contract intact) |
| `cargo fmt --check` | exit 0 |
| `cargo build --bin nxlc` | exit 0 |
| `cargo clippy --all-targets` | 311 warnings (same as P1.3); **no warning points at code added by P1.4** |

The full workspace run is recorded in the consolidated Phase 1 report. The
only failing target is the pre-existing environment-blocked `ffi_tests`
(`python` is not installed; `guest_error_propagates` and
`python_bridge_calls_functions` cannot run and are reported as failures,
never as passes). `http_tests` and `nls_tests` pass in isolation.

## 6. Regression and warnings assessment

- **Two accepted boundary pins were updated, disclosed.** The
  `stdlib_all_modules_count` assertion (16 → 17) and
  `stdlib_module_implemented_flag` (gains `Nuf`) in `compiler_tests.rs` pin
  the module table; adding a real module requires updating both. This is a
  boundary move of exactly the kind the A-series documents, not a weakening.
- No A-series, Gate 2 or B1 semantic test changed. A2 15/15, A3 19/19, A4
  28/28, A5 30/30, A6 17/17, A7 14/14, Gate 2 25/25, B1 17/17, p1.1 17/17,
  p1.2 23/23, p1.3 24/24 all remain green.
- The B1 verifier was not weakened; no IR or verifier rule changed in this
  package, and no VM code path changed.
- Clippy: no warning points at this package's code; PR-1's backlog is
  untouched, as instructed. The one pre-existing `nuf`-mentioning warning
  (`validate_startup`'s `result_large_err` in `cli.rs`) is part of the PR-1
  backlog and is unchanged.
- No dependency was introduced. No Git operation was performed.

## 7. Deferred

- The axum→NXL handler wiring (an NXL function registered as a route,
  called per request) is **Phase 2**, the NXL-authored backend, and is
  deliberately not started. This package delivers the request/response
  values such a backend will pass to its handlers.
- Binary bodies and byte-oriented fields (cookies with attributes, raw
  headers) are not represented; bodies are text, matching NXL's no-binary
  model.
- A `Response` nominal type distinct from `Map`; the map representation is
  the deliberate bridge chosen by P1.2/P1.3.

## 8. P1.4 acceptance checklist

- [x] Request values are representable and constructible in NXL
      (method, path, query, headers, cookies, body).
- [x] Response values with a status code and a JSON body are representable
      and constructible in NXL (JSON API: 201 and a header, per the audit).
- [x] Headers are case-insensitive on lookup and on `with_header` replace;
      cookies and query parameters likewise.
- [x] `json_body` parses the posted body through the P1.3 parser; invalid
      bodies are catchable errors.
- [x] Missing `header`/`query`/`cookie` are catchable errors with a message
      naming the key.
- [x] Every function is a pure transform and therefore VM/JS parity is
      achievable; it is demonstrated by executed tests.
- [x] NUF values are ordinary maps: they work with `length`, `keys`,
      `get`, `get_or`, iteration and dynamic member reads.
- [x] No new value kind, no new type-system rule, no weakened verifier.
- [x] A real NXL demonstration executes through the actual compiler and
      runtime on both the VM and the JavaScript target.
- [x] A-series, Gate 2, B1 and P1.1–P1.3 suites remain green; the two
      module-table assertions that necessarily pin the module count were
      updated and are disclosed, not deleted.
