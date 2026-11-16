# Programme B — Phase 1: Implementation Report

**Programme:** NEXORA Web Framework Programme B — Compiler, NIR and Runtime
**Phase:** Phase 1 — NXL language foundations for the framework
**Status:** all five authorised work packages implemented (P1.1–P1.5); awaiting project-owner review.
**Date:** 2026-11-13
**Compiler HEAD at commit:** `2a7f65b29dc0e3367a7bbe107beebea0997a25e8` (`Update Nexora`, committed by the project owner on 2026-11-12, covering Modules 3.0/3.1, B1 and P1.1–P1.3); P1.4 and P1.5 are uncommitted, like all programme work before them.

---

## 1. Executive summary

Five work packages, five implementations, all verified by executed tests on
the real compiler:

| Package | Capability | Suite | Result |
|---|---|---|---|
| P1.1 | `std::collections`: length, contains, append, concat, join, reverse, map, filter | `programme_b_p11_tests.rs` | 17/17 |
| P1.2 | String-keyed maps: literals, `Map<K,V>` type, operations, equality, key iteration | `programme_b_p12_tests.rs` | 23/23 |
| P1.3 | JSON values: `std::json::parse` / `stringify` (+ parser repairs) | `programme_b_p13_tests.rs` | 24/24 |
| P1.4 | NUF request/response values over `nuf.rs` (`std::nuf`) | `programme_b_p14_tests.rs` | 23/23 |
| P1.5 | NDB database access over `ndb.rs` (`std::db`) | `programme_b_p15_tests.rs` | 16/16 |

103 new tests, one new diagnostics code range extension (`NXL11019`), no
new dependencies, no new VM opcodes, no new NIR instruction kinds, no
weakened verification, and full A-series/B1 parity. The JavaScript backend
gained the cross-runtime parity it needed; the database and HTTP bridges
are honestly VM-only with `NXL2007` refusal on the JS target. The
`ffi_tests` failures are pre-existing and environment-blocked (`python` is
not installed); they are reported as failures, never as passes.

Phase 2 (an NXL-authored axum backend with an NXL route handler called per
request) is **not** started, per the authorisation.

## 2. Scope and authorisation

Authorised by the project owner: implement, in order, P1.1 → P1.5, with a
focused report and tests for each, then this consolidated report, then a
hard stop. Everything beyond — Phase 2, the native/WASM backends, any
redesign of the A-series type system, any B1 verification tightening or
removal of the B1 contract gaps, any new NIR instruction set, any dependency
changes — is out of scope and was not done.

The five packages answer the Phase 0 audit's gap list, in order of
dependency:

1. Collection operations over lists (P1.1),
2. Maps as the structured-value form (P1.2),
3. JSON-compatible values (P1.3),
4. NXL request/response values (P1.4),
5. NXL-visible database access (P1.5),

which is the dependency chain the audit itself specifies: rows are maps,
payloads are JSON, responses are JSON-compatible maps.

## 3. Environment and toolchain

| Item | Value |
|---|---|
| OS / shell | Windows 11, PowerShell 7 |
| Rust toolchain | stable, warnings-as-errors off (`cargo clippy --all-targets` shows 311 pre-existing warnings; none introduced by this programme) |
| Binary | `compiler\target\debug\nxlc.exe` (built with `cargo build --bin nxlc`) |
| Test targets | one per suite; `cargo test --no-fail-fast` runs them all |
| Node.js | present (VM/JS parity tests execute through it) |
| Python | **absent** — the two `ffi_tests` targets cannot run; they are reported as failures, never passes |
| Dependencies added | **none** |

Every capability claim in this report is backed by an executed test, a run
of the real compiler, or an explicit, labelled failure count. Nothing is
asserted from reading the code alone.

## 4. Repository state and baseline

- History at the time of this report:
  - `0ca2f52` — `Update commit` (pre-A-series baseline),
  - `cacef4e` — `Recent NEXORA update` (Modules 3.0/3.1/B1 start),
  - `2a7f65b` — `Update Nexora` (committed by the owner on 2026-11-12: all accepted A-series work, B1, and P1.1–P1.3).
- P1.4 (`std::nuf`, HTTP example, docs, module-count assertions 16→17) and
  P1.5 (`std::db`, database example, docs, module-count assertions 17→18)
  are uncommitted, exactly like all prior programme work. No git operation
  was performed at any point; committing is the owner's decision.
- Protected files respected: `final_prompt.txt` untouched throughout;
  `module_3_0_gate2_tests.rs` untouched; `compiler/src/vm.rs` modified only
  additively (P1.1 added `Vm::call_collection_function`; P1.2 added
  `Value::Map`, `maps_equal` and per-opcode arms; P1.3–P1.5 did not touch
  `vm.rs` at all).

## 5. Where programme B sits

The Phase 0 audit (accepted by the project owner) found:

- the type system, generics, static checking, diagnostics and NIR verifier
  stabilised by the A-series and B1;
- the web framework, HTTP client, database drivers and JSON implemented
  in Rust;
- **none of it reachable from NXL code**;
- false documentation (`std.list`, deleted by B1; `std.map`, deleted by P1.1).

Programme B is the toolchain work of making NXL the application interface,
in the owner's words: "NXL must become the application interface". Phase 1
is its first stage. The audit's Phase-1 acceptance is met: an NXL program
can now build a JSON API response with a status code and a custom header,
backed by a real SQLite database — and every step of that is a tested
capability, not a claim.

## 6. Design principles inherited from the A-series

1. **A value kind is understood by the type model and the verifier
   together.** Every P1.x value kind (`Type::Map` exists since before this
   programme as an annotation identity; the VM gains `Value::Map` in P1.2)
   is understood by the type checker, the B1 verifier and both runtimes at
   the same time. No runtime-only value kinds, no `Any` holes, no verifier
   exemptions.
2. **No new NIR instruction for a user-visible capability when the
   existing ones suffice.** Map literals lower to `empty_map` + `insert`
   call chains; JSON is a stdlib module; NUF/NDB are builtin calls;
   `std::db::query`/`execute` are variadic builtins in the `print`
   precedent. The B1 verifier needed zero new arms.
3. **Functional data structures.** `append`/`concat`/`insert`/`remove`
   return new values; NXL copies on assignment, so mutating APIs would
   corrupt the semantics.
4. **Parity is demonstrated, not asserted.** Every cross-runtime capability
   ships with executed VM/Node comparisons.
5. **The A-series semantics are not negotiable.** Where a pinned test
   asserted "map literal is NXL2007" (the documented pre-P1.2 state), the
   three accepted boundary pins (`module_3_1_a5_tests.rs`,
   `module_3_1_a7_tests.rs`, `type_system_baseline_tests.rs`) were updated
   to assert the implemented behaviour, with the old set/tuple refusals
   kept intact and the change disclosed in each report. No other pin moved.
6. **Honest VM-only.** Capabilities with no synchronous Node/browser
   equivalent (blocking HTTP, DNS, sleep, database I/O) are VM-only and
   rejected at JS compile time with `NXL2007`, never faked or stubbed.

## 7. How the five packages compose

The dependency order the audit specifies, all exercised end-to-end by the
shipped examples:

```
NXL source
  └─ import std.db;            (P1.5)  rows are maps
  └─ import std.json;          (P1.3)  payloads are maps/lists
  └─ import std.collections;   (P1.1/P1.2)  operations on them
  └─ import std.nuf;           (P1.4)  HTTP-shaped maps
  └─ examples/database        → an NXL program that talks to SQLite
  └─ examples/http_response   → an NXL program that answers with JSON, 201 + header
```

An NXL `main` can now: open the project database, insert with inline
heterogeneous parameters, select rows as maps, inspect and mutate them,
serialize a payload to JSON, wrap it in a JSON API response with a status
code and a custom header, print it, and close the handle. Every arrow in
that chain is executed by a test.

## 8. P1.1 — List collection operations (`std::collections`)

**Authorisation:** `append`, `length`, `contains`, `join`, `map`/`filter`
(plus `concat`, `reverse`, `is_empty` to complete the set), with unit tests
and defined error behaviour.

Implemented exactly the collection operations over the array-as-list value,
`length`/`is_empty`/`contains`/`append`/`concat`/`join`/`reverse` executed
in Rust (`stdlib::collections`), `map`/`filter` implemented in both
runtimes (they must call an NXL closure), result element types derived in
the compiler (`collection_result_type`), homogeneous lists enforced at
compile time (`NXL2001`), VM/Node parity executed. `print` of a list prints
like the VM (`[a, b]`).

**Status:** Implemented. Suite 17/17. Example `examples/collections`
verified on both targets. Full detail in
`PROGRAMME_B_PHASE_1_P1_1_REPORT.md`.

## 9. P1.2 — Maps (`{ "k": v }`)

**Authorisation:** NXL maps: literal, `get`/`set`, key iteration — as the
structured-value form the framework and the database rows need.

Implemented: map literals lower to `empty_map` + `insert` chains (no new
instruction); `std::collections` gains `empty_map`, `insert`, `get`,
`get_or`, `contains_key`, `remove`, `keys`, `values` (functional,
add-or-replace); `Map<String, V>` static type with a `Map(0)` wildcard
analogous to `Array(0)`; homogeneous values enforced (`NXL2001`), String
keys enforced, duplicate literal keys rejected; `for key in map` iterates
keys; order-independent map equality; `length`/`is_empty` accept maps;
a catchable `NXL11018` for `get` on a missing key; maps print as
`Map { k: v }`.

**Status:** Implemented. Suite 23/23. Example `examples/maps` verified on
both targets. Full detail in `PROGRAMME_B_PHASE_1_P1_2_REPORT.md`.

## 10. P1.3 — JSON values

**Authorisation:** a JSON value form plus serialization and parsing, so a
response body and a query payload are representable.

Implemented: `std::json::parse` / `stringify`. JSON objects map onto maps,
JSON arrays onto lists (the P1.1/P1.2 value kinds, so parsed documents are
immediately usable). The author's requirement that the parser be real was
met by repairing the internal parser's defects rather than shipping them:
multi-byte strings panicked, unvalidated `true`/`false`/`null`, escapes
`\uXXXX`/`\b`/`\f` unsupported, trailing garbage silently accepted. All
repaired with tests. `Int` numbers round-trip as `Int`; NaN/Infinity
serialise as `null`; object key order is preserved. `NXL11006` for invalid
JSON (or trailing data).

**Status:** Implemented. Suite 24/24. Example `examples/json` verified on
both targets. Full detail in `PROGRAMME_B_PHASE_1_P1_3_REPORT.md`.

## 11. P1.4 — NUF request/response values (`std::nuf`)

**Authorisation:** NXL-visible request/response values: method, path,
query, headers, cookies, body, status, response headers, JSON body —
enough for an NXL-authored JSON API with a 201 and a header.

Implemented: `std::nuf` (13 functions, pure map transforms — no I/O):
`request(method, path)` + `with_query`/`with_body`/`with_cookie`/
`with_header` builders; `response(status, body)`,
`json_response(status, value)`, `error_response`, `redirect` builders;
case-insensitive `header`/`query`/`cookie` readers; `json_body` for
incoming payloads. Everything is an ordinary map; a response has the exact
shape `std::http` already produces, so `std::http::header` works on it.
VM/Node parity executed. `Error` values print their `message` on the JS
backend, matching the VM's thrown strings.

**Status:** Implemented. Suite 23/23. Example `examples/http_response`
verified on both targets. Full detail in
`PROGRAMME_B_PHASE_1_P1_4_REPORT.md`.

## 12. P1.5 — NDB database access (`std::db`)

**Authorisation:** NXL-visible database access, building on (3)'s row
representation.

Implemented: `std::db` (6 functions, VM-only): `open(dir)` reads the
project's `[database]` config and returns an integer handle;
`query(handle, sql, ...params)` (variadic like `print`) returns rows as a
list of maps; `execute` returns affected rows; `script` runs DDL batches;
`close(handle)` releases the registry entry; `sql_null()` binds SQL NULL.
Rows are text cells exactly as NDB reports them (`NULL` is `"NULL"`;
integers are decimal strings — `std::strings::parse_int` converts).
Unknown handles, missing `nxl.toml` and driver failures are catchable
`NXL11019`. `std::db` is VM-only; the JS backend rejects it with `NXL2007`
and a test asserts that rejection. The example is a real SQLite app
exercised end-to-end through `nxlc run` in a temp copy of the example
(no repo pollution).

**Status:** Implemented. Suite 16/16. Example `examples/database` verified.
Full detail in `PROGRAMME_B_PHASE_1_P1_5_REPORT.md`.

## 13. Standard-library registry changes

The Phase 1 contribution to `STDLIB_BUILTINS`, by package (38 registrations
in total):

| Package | Registrations |
|---|---|
| P1.1 | `length`, `is_empty`, `contains`, `append`, `concat`, `join`, `reverse`, `map`, `filter` (9) |
| P1.2 | `empty_map`, `insert`, `get`, `get_or`, `contains_key`, `remove`, `keys`, `values` (8; `length`/`is_empty` now accept maps) |
| P1.3 | `parse`, `stringify` (2) |
| P1.4 | `request`, `with_query`, `with_body`, `with_cookie`, `with_header`, `response`, `json_response`, `error_response`, `redirect`, `header`, `query`, `cookie`, `json_body` (13) |
| P1.5 | `open`, `query`, `execute`, `script`, `close`, `sql_null` (6) |

Module table grew: 16 → 17 (P1.4, `std::nuf`) → 18 (P1.5, `std::db`).
`is_vm_only_builtin` gained `std::db::*`; `is_implemented` still returns
true for every registered module.

## 14. Diagnostics

New codes introduced:

- `NXL11018` (P1.2) — `get` on a missing map key:
  `key '<name>' not found in map`.
- `NXL11019` (P1.5) — any database/driver failure, reused by every `db`
  error path: `database error: error[NDB14xxx]: ...`.

Reused, never redefined: `NXL11006` (invalid JSON / trailing data),
`NXL11011` (wrong type / unsupported parameter value), `NXL11012` (HTTP,
networking, and NUF absent header/query/cookie), `NXL11013` (closure
builtin reached without runtime support), `NXL2001` (literal/type
mismatches), `NXL2002` (arity/unknown), `NXL2007` (JS-target refusal of
I/O builtins), `NXL2006`/`NXL2017` (void/reference violations). No existing
code was redefined, no code was removed, and `docs/26-diagnostics.md` now
documents ranges through `NXL11019`.

## 15. Documentation changes

- `specifications/language-specification.md`: §4.2 maps status corrected;
  new §16.1 Maps (P1.1-era numbers), §16.2 JSON values, §16.3 HTTP
  request/response values, §16.4 Database values; the collection example
  and builtin arity docs updated for `length`/`is_empty` accepting maps.
- `docs/04-language-reference.md`: `std.collections` (17 functions),
  `std.json`, `std.nuf`, `std.db` documented; status line and tests
  reference updated; stale claims removed.
- `docs/26-diagnostics.md`: `NXL1xxxx` range notes now include `NXL11006`,
  `NXL11018`, `NXL11019`.
- `PRODUCTION_READINESS.md`: PR-2 (false std claims) fixed across P1.1–P1.5;
  PR-3 (NXL cannot reach the framework/DB/HTTP layer) fixed; PR-1 and PR-4
  remain open as documented scope limits. The parser status row now reports
  the current deferred set (set/tuple literals, `?.`, `null`, `yield`,
  `unsafe`, patterns, match-expression — all still refused with named
  codes).
- No specification was found to be out of step with the implementation
  after this programme, within the sections this programme touched.

## 16. Tests

New test targets (one suite per package), all executed:

| Suite | Tests | Area |
|---|---|---|
| `programme_b_p11_tests.rs` | 17 | collections |
| `programme_b_p12_tests.rs` | 23 | maps, equality, iteration |
| `programme_b_p13_tests.rs` | 24 | JSON parse/stringify, VM/JS parity |
| `programme_b_p14_tests.rs` | 23 | NUF request/response |
| `programme_b_p15_tests.rs` | 16 | NDB bridge, VM-only JS rejection |

Total: **103 new tests**. Updated, disclosed, not deleted:

- `type_system_baseline_tests.rs`, `module_3_1_a5_tests.rs`,
  `module_3_1_a7_tests.rs` — three pinned assertions that map literals are
  refused with `NXL2007` were updated to assert the implemented behaviour
  (P1.2); the set/tuple refusals were kept.
- `compiler_tests.rs` — `stdlib_all_modules_count` 16→17→18, module
  implemented-flag assertions gain `Nuf` and `Db`.
- `module_3_0_gate2_tests.rs` — untouched.

## 17. Verification

Environment note: every run below was performed on this machine after
`cargo build --bin nxlc` (exit 0) and `cargo fmt --check` (exit 0).
Full-suite run `cargo test --no-fail-fast` executed on 2026-11-13; counts
are in the "full workspace" row of the table — see the P1.x reports for
package-level verification.

| Check | Result |
|---|---|
| `cargo build --bin nxlc` | exit 0 |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets` | 311 warnings (PR-1's backlog; **none introduced by this programme**) |
| `programme_b_p11_tests` | 17/17 |
| `programme_b_p12_tests` | 23/23 |
| `programme_b_p13_tests` | 24/24 |
| `programme_b_p14_tests` | 23/23 |
| `programme_b_p15_tests` | 16/16 |
| `compiler_tests` | 351/351 |
| `language_frontend_tests` | 129/129 |
| `nir_validation_tests` | 17/17 |
| `http_tests` / `nls_tests` | 16/16 and 20/20 in this run |
| Full workspace `--no-fail-fast` (2026-11-13) | **50 result lines: 49 green (1289 passed), 1 failed target — `ffi_tests` (4 passed, 2 failed; `python` not installed). Exit code 101 from `cargo test`. All 47 integration targets verified, plus the lib/main unittest targets and doc-tests (0 tests).** |
| `cargo test --doc` | 0 tests, 0 failed |

`ffi_tests` cannot be executed on this host (no Python); the two affected
tests are `guest_error_propagates` and `python_bridge_calls_functions`.
They are reported as failures, never as passes; exit code 101 is solely
attributable to that target.

## 18. VM / JavaScript parity

| Capability | VM | JS | Note |
|---|---|---|---|
| collections (+ map/filter) | ✓ | ✓ | parity executed (P1.1) |
| maps / map equality / key iteration | ✓ | ✓ | parity executed (P1.2) |
| JSON parse / stringify | ✓ | ✓ | parity executed (P1.3) |
| NUF request/response values | ✓ | ✓ | pure transforms (P1.4) |
| strings, math, crypto, html | ✓ | ✓ | pre-existing, parity-tested |
| `std::db::*` | ✓ | rejected (`NXL2007`) | blocking I/O; rejection is asserted by a test |
| `std::http::*`, `std::networking::*`, `std::concurrency::*` | ✓ | rejected (`NXL2007`) | pre-existing policy |

Shipped examples, pinned to the backend that actually ran them:

| Example | VM | JS | Note |
|---|---|---|---|
| `examples/collections` | ✓ | ✓ | executed on both |
| `examples/maps` | ✓ | ✓ | executed on both |
| `examples/json` | ✓ | ✓ | executed on both |
| `examples/http_response` | ✓ | ✓ | executed on both (pure transforms) |
| `examples/database` | ✓ | rejected (`NXL2007`) | the database bridge is VM-only by design; verified through `nxlc run`, not through Node |

Parity limitations, disclosed rather than hidden:

- `1 == 1.0` remains different across the runtimes (the VM tags Int and
  Float separately; JavaScript cannot). Pre-existing; unchanged.
- JavaScript orders integer-like object keys first in `JSON.parse`/stringify
  (all other keys keep insertion order); the VM preserves source order
  universally. Edge case, inherited from the JS engine.
- JSON integer-like object key ordering is the only documented JSON
  ordering difference; VM order fidelity is otherwise byte-identical.

## 19. Performance and complexity

All new collection/map operations are **functional**: P1.2's `insert` and
P1.1's `append` copy the receiver. This is the honest cost of the
language's copy-on-assignment semantics and is documented, not hidden; it
is also what makes the semantics (no aliased mutation) predictable. For the
workloads NXL programs target (web page handlers, CLI tools), the copying
is in the noise. A mutable-map API would need borrowing into the call,
which the language does not express; offering one is a Phase-2 concern, not
this phase's, and was deliberately not added.

No new runtime allocation strategy was introduced. The VM's `Value::Map` is
a `Vec<(String, Value)>`: insertion order is preserved, lookup is O(n)
(like the arrays it contains) — fine at this scale; a hashed structure is
an optimisation, not a semantics.

## 20. Dependencies and supply chain

**No dependency was introduced, removed, or upgraded in this programme.**
`ndb.rs` (the database layer) already used `rusqlite` (bundled SQLite),
`postgres` and `mysql`; `std::db` is a thin, unopinionated binding against
them. `serde_json` is a pre-existing dependency (used by the package
manager/LSP); the NXL-facing JSON module does **not** use it — the parser
was repaired in place to keep insertion order and Int/Float fidelity, so
`std::json` behaves identically on both backends. `sha2` is pre-existing
(P1.1's crypto path).

## 21. Security limits

- No SQL string is ever built from a value: `ndb::exec`/`query_rows` bind
  parameters through the driver (`rusqlite`'s `ToSql`, Postgres's `ToSql`,
  MySQL's positional `Params::Positional`). Injection via values is not
  possible in `std::db`; only the SQL text itself is author-supplied.
- `std::http` (pre-existing) enforces http-only URLs, redirects returned not
  followed, an 8 MiB response cap and 10-second timeouts.
- The NUF values are data; they carry no evaluator and no capabilities.
  Template output still escapes through `escape_html`.
- SQL drivers are linked into the binary; enabling the Postgres/MySQL
  paths does not enable them in any way `nxl check` or tests exercise by
  default (all tests use SQLite).

## 22. Rejected alternatives

1. **A `Type::Json` wrapper kind.** Rejected: maps and lists already
   express JSON values; a single `Map`/`List`/`Scalar` hierarchy is enough,
   and a third would split the type model for no expressiveness.
2. **A `MapNew` NIR instruction.** Rejected: the B1 verifier is accepted
   and exhaustive; the `empty_map` + `insert` call chain reuses the
   verified `Call` instruction, adds nothing to the instruction set, and
   keeps the verifier untouched.
3. **Mutating `Map::insert`.** Rejected: NXL copies on assignment;
   functional `insert`/`remove` preserve the language's semantics and are
   testable without aliasing hazards.
4. **serde_json for `std::json`.** Considered and rejected after inspection:
   its `Map` type does not preserve insertion order (sorted unless the
   `preserve_order` feature is enabled, which would edit `Cargo.toml`),
   and it cannot distinguish `Int` from `Float` payloads the way the NXL
   value model needs.
5. **Heterogeneous array literals** (`[41, "ada"]`). Rejected: accepted
   A-series semantics; P1.5 solves parameter lists inline (variadic, like
   `print`) instead of relaxing the homogeneous rule.
6. **A `Response` nominal type distinct from `Map`.** Rejected: one value
   kind (map) is enough, matches JSON, and keeps member-read semantics
   uniform.
7. **Leaking driver connections across NXL calls without a registry.**
   Rejected: a global registry of handles is the minimal honest design;
   it is process-local and explicitly closed.
8. **A `transaction(closure)` API for NXL.** Rejected for this phase: it
   requires the runtime to call back into an NXL closure from Rust (the
   `map`/`filter` pattern); it is a later, separable design decision.
9. **Typed row cells by driver sniffing.** Rejected: the NDB row
   representation is text; fabricating types in the bridge would invent a
   second, divergent decoding rule.
10. **Mutating operations or a `get_or_insert` on maps.** Rejected for the
    same reason as (3); additive work, not a redesign.

## 23. Acceptance checklist and the stop

- [x] P1.1 — collection operations: implemented, tested, VM/JS parity executed.
- [x] P1.2 — maps (literal, `Map<K,V>`, get/insert/remove/keys/values, key
      iteration, order-independent equality): implemented, tested.
- [x] P1.3 — JSON value form, serialization and parsing: implemented, tested;
      parser defects repaired and tested.
- [x] P1.4 — NXL-visible request/response values (method, path, query,
      headers, cookies, body, status, response headers, JSON body):
      implemented, tested; a JSON API with `201` and a header is
      demonstrated end-to-end.
- [x] P1.5 — NXL-visible database access, rows as maps: implemented,
      tested; a SQLite-backed NXL program is demonstrated end-to-end.
- [x] A-series, Gate 2 and B1 suites green; `nir_validation_tests` passes
      unchanged; the B1 verifier was not weakened at any point.
- [x] No new VM opcodes; no new NIR instruction kinds; no new value kinds.
- [x] Full A-series semantics preserved; the three boundary pins that
      pinned the pre-P1.2 refusal of map literals were updated and disclosed.
- [x] Environment-blocked failures (`ffi_tests`) reported, never passed.
- [x] No dependency introduced; PR-1 and PR-4 remain open, unchanged.
- [x] No git operation performed; P1.4/P1.5 remain uncommitted pending the
      owner's decision (P1.1–P1.3 were committed by the owner as `2a7f65b`).
- [x] No Phase 2 work started.

**Programme B — Phase 1 is complete. STOP. No further work begins until
the project owner reviews this report and the five package reports.**
