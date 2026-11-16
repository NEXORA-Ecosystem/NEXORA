# Programme B — Phase 1, Work Package P1.5

## NXL-visible database access

**Status:** implemented and verified; awaiting review.
**Scope:** NXL access to the project's configured database through the NDB
layer, with rows as ordinary maps — the same value kind JSON documents and
NUF request/responses use.
**Language semantics:** no accepted A-series rule was changed. No new type
kind was introduced: rows are maps, parameters are ordinary NXL values, and
the database bridge is an ordinary standard-library module. The module is
VM-only because it performs blocking I/O.

---

## 1. What was missing

The Phase 0 audit found that the database layer (`ndb.rs`: SQLite,
Postgres, MySQL, MariaDB; migrations; seeds; transactions) is implemented
in Rust, that rows are representable as `BTreeMap<String, String>`, and that
NXL has no way to open, query or write a database. PR-3 lists the database
as part of the missing NXL-host surface, and the audit's acceptance ask is
a database-backed example reachable from NXL.

## 2. Design

### 2.1 Rows are maps — the same value the other packages built

P1.2 made maps real, P1.3 made JSON real, P1.4 made request/response maps
real. A database row is the same value: `{ "name": "ada", "score": "41" }`.
`std::db` returns a `List` of such maps from `query`, so every operation
from P1.1–P1.3 works on rows: `collections.length`, `collections.get`,
`for row in rows`, member reads, JSON serialization. No new type kind.

Cell values are **text**, exactly as the NDB layer reports them: SQL
`NULL` is the string `"NULL"`, and integers arrive as decimal strings.
`std::strings::parse_int`/`parse_float` (already implemented) convert them
in one call. This is documented rather than hidden.

### 2.2 Handles, not connections, cross the language boundary

NXL values cannot carry a driver connection, so connections live in a
process-wide registry owned by the `std::db` module and NXL programs hold
**integer handles** (`1`, `2`, …). `std::db::open(dir)` connects the
database configured by `dir/nxl.toml` (`[database] driver = "sqlite" |
"postgres" | "mysql" | "mariadb"`), and `std::db::close(handle)` releases
it. An unknown or already-closed handle is a catchable error (`NXL11019`).
The registry is process-local; each `nxl run` starts fresh.

| Function | Signature | Behaviour |
|---|---|---|
| `open(dir)` | `(String) -> Int` | opens the configured database; returns a handle |
| `query(handle, sql, ...params)` | `(Int, String, ...) -> Value` | runs a parameterized query; rows as a list of maps |
| `execute(handle, sql, ...params)` | `(Int, String, ...) -> Int` | runs a parameterized statement; affected-row count |
| `script(handle, sql)` | `(Int, String) -> Value` | runs a multi-statement DDL script |
| `close(handle)` | `(Int) -> Bool` | closes the handle; returns whether it was open |
| `sql_null()` | `() -> Value` | binds SQL `NULL` as an inline parameter |

### 2.3 SQL parameters are inline, like `print`'s arguments

NXL array literals are homogeneous, and SQL parameters are heterogeneous by
nature (`("ada", 41)`). An inline parameter list cannot be built as a valid
array literal, so — mirroring `print` — `query` and `execute` accept their
parameters **variadically**:

```nxl
std.db.execute(handle, "INSERT INTO learners (name, score) VALUES (?, ?);", "ada", 41);
```

`Int` and `Float` bind as numbers, `Str` binds as text, `Bool` binds as
`1`/`0`, and `std.db.sql_null()` binds as SQL `NULL`. (`sql_null` is named
that because `null` is a keyword, so `std.db.null()` cannot be written.)
`std::db::query`/`execute` are declared in the one builtin table; their
compile-time arity is variadic (`Some(None)` in `builtin_arity`, the
`print` precedent) so calls with any parameter count lower and verify.

### 2.4 VM-only, by design

The module performs blocking I/O against a real engine, so it is VM-only:
`is_vm_only_builtin` covers `std::db::*` and the JavaScript backend rejects
these calls at compile time with `NXL2007`. Tests assert that rejection.

### 2.5 Error behaviour

| Situation | Behaviour |
|---|---|
| `open` on a directory without `nxl.toml` | catchable error `NXL11019` |
| unknown or already-closed handle | catchable error `NXL11019` |
| driver/connection/SQL failure | catchable error `NXL11019` |
| parameter value that is not bindable | catchable error `NXL11011` |

`NXL11019` (database/driver failure) is the one new subsystem code,
documented in `docs/26-diagnostics.md` (range now `NXL11001`–`NXL11019`).
The existing `NDB140xx` codes from the NDB layer are carried in the
message text. All errors are ordinary `StdlibError`/`VmFault::Throw`
values, so `try`/`catch` handles them; no panic and no unsafe access is
involved.

## 3. Files changed

| File | Change |
|---|---|
| `compiler/src/stdlib.rs` | new `db` module (open/close/registry, param conversion, rows-as-maps); module registration (`StdlibModule::Db`, `std::db`/`db`); VM-only prefix added to `is_vm_only_builtin`; 6 builtin registrations; `call_builtin` variadic arity for `query`/`execute`; `db` doc-table row |
| `compiler/src/nir.rs` | `"std::db::query" | "std::db::execute" => Some(None)` — variadic, the `print` precedent |
| `compiler/src/backend.rs` | no changes (the VM-only prefix is what rejects `std::db::*` calls at JS compile time) |
| `compiler/tests/programme_b_p15_tests.rs` | new suite, 16 tests |
| `compiler/tests/compiler_tests.rs` | `stdlib_all_modules_count` 17 → 18; `stdlib_module_implemented_flag` gains `Db` |
| `examples/database/src/main.nxl` | the SQLite-backed learner-score demonstration |
| `examples/database/nxl.toml` | project manifest with `[database] driver = "sqlite"` |
| `specifications/language-specification.md` | new §16.4 "Database values" |
| `docs/04-language-reference.md` | `std::db` documented (6 functions); status line; tests reference |
| `docs/26-diagnostics.md` | range now covers `NXL11019` |
| `PRODUCTION_READINESS.md` | PR-3 updated (P1.5 complete) |

No protected file was modified. `final_prompt.txt` is untouched;
`compiler/src/vm.rs` was not modified in this package at all.

## 4. Demonstration

`examples/database/src/main.nxl` opens the project's SQLite database,
creates a `learners` table, clears it, inserts two learner rows with inline
parameters, runs a parameterized `SELECT`, prints each row (an ordinary
map) and the row count, then closes the handle. Its output, verified by
`the_shipped_database_example_runs`:

```
Map { name: ada, score: 41 }
Map { name: grace, score: 67 }
2
```

It runs through the real toolchain:

- `cd examples/database && nxlc run` → the output above (project mode, the
  VM is preferred; the JavaScript target rejects `std::db::*` with
  `NXL2007` by design).

The test executes `nxlc` as a subprocess on a temporary copy of the
example, so the working tree is never polluted with a generated
`database/learners.sqlite`. The demo itself is repeatable: every run it
clears the table before inserting.

## 5. Tests

`compiler/tests/programme_b_p15_tests.rs` — 16 tests:

| Area | Tests |
|---|---|
| Demonstration | `the_shipped_database_example_runs` |
| Open/close | `two_open_calls_return_different_handles`, `close_reports_whether_the_handle_was_open`, `an_unconfigured_directory_is_a_catchable_error`, `an_unknown_handle_is_a_catchable_error` |
| Data paths | `create_insert_and_query_round_trip`, `rows_are_maps_with_string_cells`, `null_cells_read_as_the_string_null`, `bool_params_bind_as_one_and_zero`, `float_params_bind_as_numbers`, `execute_reports_the_affected_row_count`, `script_runs_a_multi_statement_script`, `query_of_an_empty_table_returns_an_empty_list`, `two_projects_keep_independent_handles` |
| Parameter errors | `an_unsupported_parameter_value_is_rejected` |
| VM/JS boundary | `db_calls_are_rejected_by_the_javascript_backend` |

Exact commands and results (run from `C:\xampp\htdocs\nxl\compiler`):

| Command | Result |
|---|---|
| `cargo test --test programme_b_p15_tests` | 16 passed, 0 failed, 0 ignored |
| `cargo test --test compiler_tests` | 351 passed, 0 failed (module table updated from 17 to 18) |
| `cargo test --test language_frontend_tests` | 129 passed, 0 failed |
| `cargo test --test nir_validation_tests` | 17 passed, 0 failed (B1 contract intact) |
| `cargo test --test http_tests` | 16 passed, 0 failed |
| `cargo fmt --check` | exit 0 |
| `cargo build --bin nxlc` | exit 0 |
| `cargo clippy --all-targets` | 311 warnings (same as P1.3 and P1.4); **no warning points at code added by P1.5** |

The full workspace run is recorded in the consolidated Phase 1 report. The
only failing target is the pre-existing environment-blocked `ffi_tests`
(`python` is not installed; `guest_error_propagates` and
`python_bridge_calls_functions` cannot run and are reported as failures,
never as passes). `http_tests` and `nls_tests` pass in isolation.

## 6. Regression and warnings assessment

- **Two accepted boundary pins were updated, disclosed.** The
  `stdlib_all_modules_count` assertion (17 → 18) and
  `stdlib_module_implemented_flag` (gains `Db`) in `compiler_tests.rs` pin
  the module table; adding a real module requires updating both. This is
  the same kind of documented boundary move as P1.4's, not a weakening.
- No A-series, Gate 2 or B1 semantic test changed. A2 15/15, A3 19/19, A4
  28/28, A5 30/30, A6 17/17, A7 14/14, Gate 2 25/25, B1 17/17, P1.1 17/17,
  P1.2 23/23, P1.3 24/24, P1.4 23/23 all remain green.
- The B1 verifier was not weakened; `nir_validation_tests` passes unchanged.
- `builtin_arity` gained one arm (`print` precedent): the variadic
  database builtins lower through the same verified `Call` instruction;
  no verifier rule changed.
- Clippy: no warning points at this package's code; PR-1's backlog is
  untouched, as instructed.
- No dependency was introduced (`ndb.rs` uses the already-vendored
  `rusqlite`, `postgres` and `mysql` crates; no new crate was added).
  No Git operation was performed.

## 7. Deferred

- The axum→NXL handler wiring (an NXL function as a route, called per
  request) is **Phase 2**, the NXL-authored backend, and is deliberately
  not started.
- Transactions as a language-level `transaction(fn)` scope would need the
  runtime to call an NXL closure from Rust (like `map`/`filter`); the NDB
  transaction primitive is used internally by the CLI and migrations, not
  exposed to NXL yet.
- Typed cell values (Int/Float/Bool rather than text): the NDB row
  representation is text everywhere, so integers arrive as decimal strings;
  `std::strings::parse_int`/`parse_float` convert them. A typed row decoder
  would need driver-specific knowledge the bridge deliberately does not
  duplicate.
- Bind of `Unit` as a parameter is `null()`-only; NXL has no `null` literal.

## 8. P1.5 acceptance checklist

- [x] An NXL program opens the project's configured database
      (`examples/database/nxl.toml` → `[database]`).
- [x] Rows are maps: `{ name: ada, score: 41 }`, with every P1.1–P1.3 map
      and list operation working on them.
- [x] Parameterized SQL with inline parameters (heterogeneous: String, Int,
      Float, Bool, NULL).
- [x] `execute` reports the affected-row count; `script` runs DDL batches;
      `query` returns a list of maps; `close` releases the handle.
- [x] Unknown handles, missing configuration and driver failures are
      catchable errors (`NXL11019`); bad parameter values are `NXL11011`.
- [x] The JavaScript backend rejects the module at compile time with
      `NXL2007`, and a test asserts that rejection.
- [x] The A-series, Gate 2, B1 and P1.1–P1.4 suites remain green; the two
      module-table assertions that necessarily pin the count were updated
      and are disclosed, not deleted.
