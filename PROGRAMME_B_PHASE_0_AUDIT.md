# NEXORA — PROGRAMME B, PHASE 0: REPOSITORY AUDIT AND BASELINE

Programme: Web Framework and Backend Development (the master prompt in
`httpserver.txt`)
Phase: 0 — Repository Audit and Baseline
Status: **PHASE 0 COMPLETE — awaiting approval. No source code was modified.**
Date: 2026-11-12
Platform: Windows x64 (Rust 1.99.0 / cargo, Node 24.19.0)

## 0. Method and constraints honoured

Every item of `httpserver.txt` was inspected against the repository as it
stands, not against the document's claims:

- the grammar, lexer, parser, AST, type checker, compiler, VM and backends;
- the web framework, the template engine, the project-driven router and the
  HTTP server;
- the database layer, the authentication surface, the CLI and the templates;
- the complete test suite, run and recorded exactly.

Per the phase's own rule, **no source code was modified in this phase**. The
only artefact this phase adds is this report. No Git operation of any kind was
performed: no staging, commit, push, stash, pull, merge, rebase, branch, tag,
checkout or reset.

## 1. Repository state (baseline)

| Item | Value |
| --- | --- |
| Branch | `main` |
| HEAD | `cacef4e58da4246ee0f9cc2aa79bf50b792d8b06` |
| Modified, tracked | 18 files (+3,089 / −505 lines) |
| Untracked | 17 files: 6 module reports, the A-series completion record, 6 module test suites, `docs/26-diagnostics.md`, `specifications/language-conformance.md`, `final_prompt.txt`, and this audit |
| Staged | none |
| Stashes | none |
| Protected files | `final_prompt.txt` `D61FB5FE…`, `compiler/tests/module_3_0_gate2_tests.rs` `337A515C…`, `compiler/src/vm.rs` `BC015052…` — all unchanged |

The document refers to "the 16 modified files and 5 new files identified in
the latest development report". The actual state is **18 modified and 17
untracked** (16 before this phase's report), because the Module 3.1 A-series
(A2–A7) added six test suites, seven documents and one grammar reconciliation
on top of that earlier state.

The uncommitted work is the accepted A-series: it is complete, regressed and
formally closed, and it is **not** at risk. No regression risk is outstanding
from it beyond the environmental gap in §2.

## 2. Test evidence (exact)

Full workspace, `cargo test --workspace --no-fail-fast`:

- **43 suites green**
- 1 suite failing: `ffi_tests` — **2 failures, both environmental**:
  `guest_error_propagates` and `python_bridge_calls_functions` both fail with
  `Spawn("'python': program not found")`. Python is not installed on this
  host. These are pre-existing to the A-series, unrelated to it, and remain
  **unresolved environmental gaps — not passing tests**.

Module suites (all green): Gate 2 **25**, A2 **15**, A3 **19**, A4 **28**,
A5 **30**, A6 **17**, A7 **14**; plus `generics_tests` 46,
`language_frontend_tests` 129, `compiler_tests` 351, `nls_tests` 20,
`ownership_tests` 48, `wasm_backend_tests` 26, `http_tests` 16,
`templates_tests`, `dev_tests`, `ndb_tests`, `concurrency_tests` and the rest.

Toolchain gates: `cargo fmt --all -- --check` **exit 0**;
`cargo build --bin nxlc` **exit 0**; `cargo clippy --workspace --all-targets`
**exit 0 with 308 warnings**.

> **Finding 2.1 — the repository's own CI clippy gate is red.**
> `.github/workflows/ci.yml` runs `cargo clippy --all-targets -- -D warnings`.
> 288 of the 308 warnings are `result_large_err` on the oversized `CliError`
> (pre-existing: `CliError` was already 152 bytes, over the lint's 128-byte
> threshold, before the A-series; A6 widened it to 224 bytes by adding
> `notes`, `rendered` and `additional`). The remaining ~20 are spread across
> `hir.rs`, `mobile.rs`, `nir.rs`, `project.rs`, `stdlib.rs`, `vm.rs`,
> `wasm_backend.rs` and two test files, including three `too_many_arguments`
> warnings on signatures the A-series extended (`hir.rs` `resolve_type` /
> `type_diagnostic`, `project.rs` `load_module`). CI therefore fails today
> on the pre-existing code, and the A-series added a handful of warnings to a
> gate that was already failing. **This needs a decision** (silence the lint
> for `CliError`, box the error type, or relax the gate) — it is not a
> regression, but it is not green either.

## 3. Feature classification

Classification vocabulary: **Implemented**, **Partial**, **Experimental**,
**Missing**, **Broken**.

### 3.1 The NXL language and runtime

| Area | Status | Evidence |
| --- | --- | --- |
| Lexer, parser, AST, HIR, NIR, VM, JS/Rust/WASM backends | Implemented | `compiler/src/{lexer,parser,ast,hir,nir,vm,backend,wasm_backend}.rs`; the A-series conformance suite compiles every specification example |
| Types: `Int`, `Float`, `Bool`, `String`, `Void`, `Array<T>`, `[T]`, `&T`, `&mut T` | Implemented | `type_system_baseline_tests` |
| Generic functions, structs, enums, aliases, methods, constraints | Implemented | `generics_tests` 46, A3 suite 19 |
| Modules: paths, aliases, selected imports, cross-module identity | Implemented | A2 suite 15 |
| Static checks: arguments, assignment, returns, references, ownership | Implemented | A4 suite 28 |
| Diagnostics: codes, file-exact locations, JSON, LSP | Implemented | A6 suite 17, `docs/26-diagnostics.md` |
| **Arrays: literal, index read/write, iteration, bounds** | **Implemented** | probe: `a[0]=9` → `9`; out-of-bounds → catchable `NXL9001` |
| **Arrays: append, length, contains, map, filter** | **Missing** | probe: `a.push(2)` → runtime `type 'Array' has no method 'push'`; `a.len()` → same |
| **Maps / dictionaries** | **Missing** | probe: `let m = { "k": 1 }` → `NXL2007` (parsed, not lowered) |
| **JSON values and serialization** | **Missing** | probe: `let j = { "a": 1 }` → `NXL2007`; `serde_json` is Rust-side only |
| Strings: 15 `std::strings` builtins, interpolation, escaping | Implemented | `stdlib.rs`, `html.rs` |
| Errors: `try`/`catch`/`finally`, typed catch, `throw` | Implemented | language frontend tests |
| Concurrency: `spawn`, `await`, channels, `async` | Experimental | VM-only; JS/Rust refuse with `NXL2007` |
| `std::http` / `std::networking` / `std::crypto` / `std::math` | Implemented | stdlib parity tests; `std::http` is VM-only |
| **Database access from NXL** | **Missing** | NDB is Rust-side; there is no `std::db` module |
| **NXL request/response types** | **Missing** | `compiler/src/web.rs` states it: "NXL has no HTTP types, so a page is a template, not a handler" |
| `Char`, `Byte`, `Date`, `Time`, `Duration`, `null`, tuples, sets, `Option`/`Result` values, `?.`, `new`, `yield`, `unsafe`, bitwise/shift/`in`/`is`/`..`, match-expression | Deferred (parsed, refused with a named diagnostic) | `specifications/language-conformance.md` |

> **Finding 3.1 — a documentation claim is wrong.**
> `specifications/language-specification.md` §16 says "the runtime's
> `std.list` builtins operate on list values". **No `std.list` builtin
> exists** — a repository-wide search finds that sentence and nothing else.
> The language's list capability is the array itself: index, write, iterate,
> bounds. The spec must be corrected to say that.

### 3.2 The web platform

| Area | Status | Evidence |
| --- | --- | --- |
| HTTP server | **Implemented** | `nuf.rs`: axum/hyper over tokio; `App::serve`/`bind`; `web.rs` builds a project-driven server from `[[route]]` |
| Routing: methods, path parameters, groups | Implemented | `nuf.rs`, `web.rs` |
| Request: path, query, headers, cookies, body | Implemented (Rust API) | `nuf.rs` `query_params`, `session_token_from`; `web.rs` binds path/query/form values as template variables |
| Response: status, headers, JSON, text, HTML, redirect | Implemented (Rust API) | `nuf.rs` `json_response`, `error_response`, `redirect` |
| 404 / 500 handling | Implemented | `web.rs` `not_found` route with a real 404 status; `nuf::error_response` |
| Middleware, controllers, services, DI | Implemented | `nuf.rs` `App::get/post`, `ServiceContainer`, auth guard, CORS, logging |
| Sessions, cache, events, queues, WebSockets | Implemented | `nuf.rs` |
| Authentication, authorization, CSRF | Implemented | `nuf.rs` argon2id users, sessions, CSRF double-submit |
| OpenAPI generation | Implemented | `nuf.rs` `openapi`/`openapi_json` |
| Templates | Implemented | `html.rs`: `.nxlhtml` with `<nxl>` blocks and escaped `<nxl expr>`; nothing is executed as a system command |
| Static assets, public directory | Implemented | `web.rs`; the web template ships `public/` |
| Forms and declarative validation | Implemented (declarative) | `[[route]] validate = [...]`; failure re-renders with 422 and `error` bound |
| CLI: `new` (console/web/mobile), `run`, `build`, `check`, `test`, `fmt`, `lint`, `dev`, `serve`, `db:*`, `pack`, `publish`, `audit`, `install`, `doctor`, `repl`, `bench`, `bridge`, `mobile` | Implemented | `cli.rs` |
| Binary name | `nxlc` (the document's `nexora` is the proposed name; the installer places `nxlc` in `~/.nexora/bin`) | `Cargo.toml`, `install/unix/install.sh` |
| Database: SQLite (bundled), PostgreSQL, MySQL/MariaDB; parameterized queries; transactions; migrations and rollback; seeds; pagination/filtering | Implemented | `ndb.rs` (`rusqlite`, `postgres`, `mysql`), `ndb_tests` |
| Package manager: install/audit/publish, lockfiles, local registry | Implemented | `pkg.rs` |
| Language server, debugger/IDE, mobile, FFI/C ABI, WASM/Rust backends | Implemented / Partial | `nls.rs`, `debugger.rs`, `mobile.rs`, `cabi.rs`, `wasm_backend.rs` |
| CI: fmt, clippy, tests on 3 OSes, dependency audit, build | Implemented | `.github/workflows/ci.yml` — **but see Finding 2.1** |

## 4. Roadmap assessment — what is already implemented and is therefore not re-planned

The document's roadmap is written against an older snapshot. Against the
repository as it stands:

| Roadmap item | Assessment |
| --- | --- |
| 01 / Phase 1 — strengthen the language | **Mostly implemented** (the A-series did the type system, generics, diagnostics and conformance). **Remaining:** NXL collection operations, maps, JSON values/serialization, NXL request/response types, NXL-visible database access. |
| 02 / Phase 2 — HTTP server and request/response API | **Implemented** (axum/tokio; `web.rs` project routing; JSON, status, headers, query, 404, size limits). **Not** exposed as NXL types. |
| 03 / Phase 3 — the web framework | **Implemented** (NUF: routing, groups, handlers, middleware, layouts/partials, escaping, assets, forms, validation, error pages, logging, environment config). |
| 04 / Phase 4 — database and persistence | **Implemented** (three drivers, migrations, transactions, seeds, pagination, injection-safe queries). |
| 05 / Phase 5 — authentication and security | **Implemented** (argon2id, sessions, login/logout, access control, CSRF, cookies, validation, security headers, rate limiting). |
| 06 / Phase 6 — CLI and scaffolding | **Implemented** (the whole command surface, three project templates, smoke tests). The only naming work is documenting `nxlc` as the real name and the `nexora` alias the document uses. |
| 07 / Phase 7 — package management and PHP/Python adapters | Package management **implemented**; the **PHP/Python adapters do not exist** and are not designed. |
| 08 / Phase 8 — production verification | **Partially implemented**: CI (fmt/clippy/tests on 3 OSes/audit/build), release workflows, 43 green suites, but the clippy gate is red (Finding 2.1) and two FFI tests are environmentally blocked. |

Per the instruction to ignore what is already implemented, **Phases 2–7 of the
document's roadmap are not re-planned**. The genuine remaining work is on the
NXL side, and it is what the document's own "first major milestone" reduces
to: a real HTTP server ✓, a request/response API ✓ — but **reachable from
NXL code** ✗ — reliable NXL collection operations ✗, a working multi-page
website ✓, a database-backed example (Rust-side ✓, NXL-side ✗), and automated
tests demonstrating all five ✓ except the NXL-authored parts ✗.

## 5. Risks

| # | Risk | Severity | Note |
| --- | --- | --- | --- |
| R1 | The CI clippy gate is red (Finding 2.1) | Medium | Pre-existing; the A-series added a few warnings to it. Any "CI is green" claim is currently false. |
| R2 | Two FFI tests cannot run without Python | Low | Environmental; blocks only the Python bridge. |
| R3 | The whole A-series plus the accepted Module 3.0 work is uncommitted | Medium | A single `git` accident loses ~3,000 lines of accepted work. Change control is the programme's decision, not the agent's. |
| R4 | Adding NXL maps/JSON/request-response types touches the type system that A2–A4 just stabilised | High | Must not disturb: the canonical naming model, the type-erasure generic strategy, the static-check rules, or the diagnostic contract. |
| R5 | The framework is Rust-side; NXL is the page language | Medium | This is the architectural gap the document's Phase 1 item 7 names. It is a language decision, not a bug. |
| R6 | The specification's `std.list` claim is false (Finding 3.1) | Low | Documentation defect; must be corrected so the spec stays trustworthy. |
| R7 | `nexora` vs `nxlc` naming mismatch between the document, the templates and the binary | Low | The templates tell a developer to run `nexora dev`; the installed binary is `nxlc`. |

## 6. Dependencies

- **Phase 1 language work** depends on the accepted A-series foundations: the
  canonical naming model, the type-erasure strategy, the A4 static rules and
  the A6 diagnostic contract. New types must be added without disturbing any
  of them.
- **NXL request/response types** depend on the language gaining a
  JSON-compatible value form first (maps and serialization), because a
  response body is structured data.
- **An NXL-visible database** depends on the value model (rows are maps) and
  on FFI/FFI-boundary decisions; the NDB layer itself needs no change.
- **PHP/Python adapters** (the only unimplemented roadmap item) depend on an
  interoperability mechanism that is not designed; the document is explicit
  that they must stay optional and must not become the backend's engine.
- **CI repair** depends on a decision about the `CliError` size lint.

## 7. Proposed sequence (for approval — nothing below is started)

**Phase 1 — NXL language foundations for the framework** (the document's
Phase 1, scoped to what is genuinely missing)
1. NXL collection operations: `append`, `length`, `contains`, `join`, and
   `map`/`filter` — with unit tests and defined error behaviour.
2. NXL maps: literal, `get`/`set`, key iteration — as the structured-value
   form the framework and the database rows need.
3. NXL JSON-compatible values: a `json` value form plus serialization and
   parsing, so a response body and a query payload are representable.
4. NXL-visible request/response types: method, path, query, headers, cookies,
   body, status, response headers, JSON body — enough for an NXL-authored
   JSON API with a 201 and a header.
5. NXL-visible database access, if (3) gives a row representation.
6. Correct the `std.list` claim in the specification; document `nxlc` as the
   CLI name with the `nexora` alias.

Acceptance: the document's Phase 1 criteria — search results collected and
rendered; collection operations with unit tests and defined errors; existing
programs keep passing — **plus** one end-to-end demonstration that an NXL
program can build a JSON response with a status code and a header.

**Phase 2 — the NXL-authored backend**, on the existing axum foundation:
route an NXL handler, read a query parameter, return 201 with a JSON body and
a header, and return a real 404 for an unknown route — with HTTP-level
integration tests and VM/JavaScript parity for the language parts.

**Phase 3 — the database-backed example and the five-part demonstration** the
document asks for (server, request/response API, NXL collections, multi-page
site, database example) with automated tests for each.

**Phase 4 — production verification**: repair the clippy gate, close the
Python FFI gap on a Python-enabled host, extend the conformance suite to the
standard library, and document the deployment and security posture.

Deferred by recommendation, not by omission: the PHP/Python adapters (Phase 7
of the document), because they are optional by the document's own argument and
have no validated mechanism yet.

## 8. Gate

Phase 0 is complete: findings, risks, dependencies and the proposed sequence
are presented above. **No implementation has been started, and no source file
has been modified.** The next action requires an explicit approval of the
sequence in §7 (or a different one), and separately an authorisation for the
Git change control that would put the accepted A-series work under version
control.
