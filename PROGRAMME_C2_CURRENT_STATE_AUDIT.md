# Programme C2 Current State Audit

**Programme:** NEXORA Programme C2 | **Activity:** initiation assessment and planning
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **HEAD:** `b7cd56f4dc8c99f7b4c003d7376b0399bc9818d0` (aligned with `origin/main`, clean tree)
**Evidence basis:** direct source inspection during Programme C/C1/V1, existing test suite, `PROGRAMME_C_*` and `PROGRAMME_C1_*` reports, CI run `51411178335` (attempt 3, success).
**Mode:** read-only. No source, test, dependency, workflow or Git change was made.

Status vocabulary: **IAV** IMPLEMENTED AND VERIFIED · **IBPV** IMPLEMENTED BUT PARTIALLY VERIFIED · **IBNV** IMPLEMENTED BUT NOT VERIFIED · **PI** PARTIALLY IMPLEMENTED · **NI** NOT IMPLEMENTED · **UNK** UNKNOWN.

---

## 1. Baseline

| Item | Value |
|---|---|
| Path / branch | `C:\xampp\htdocs\nxl` / `main` |
| HEAD | `b7cd56f` ("Programme C1/V1: record successful cross-platform CI"), parent `5f957c3` |
| Working tree | clean; no staged or untracked files |
| Compiler | `nxl-compiler 0.1.1`, binary `nxlc`, Rust edition 2021 |
| Toolchain (local) | rustc/cargo 1.100.0, `stable-x86_64-pc-windows-msvc` |
| Host | Windows x86_64; Node.js v26.13.1; no macOS, no Linux (no WSL distro, no Docker) |
| CI | run `51411178335` (#29), attempt 3: all 7 jobs SUCCESS (fmt, clippy, dependency-audit, release build, Ubuntu/Windows/macOS tests) |
| Test suite | 53 workspace targets, 1,365 tests passing locally (Windows) |

Source size: 36 modules in `compiler/src`, largest `nir.rs` (499 KB), `vm.rs` (163 KB), `stdlib.rs` (118 KB), `cli.rs` (117 KB), `backend.rs` (108 KB), `wasm_backend.rs` (88 KB). Tests: 50 integration files. Docs: 74 root Markdown files, 34 under `docs/`, plus `specifications/` (language specification, constitution, conformance matrix, EBNF grammar, design documents).

## 2. A. Language core and compiler

| Component | Status | Evidence |
|---|---|---|
| Lexer | IAV | `lexer.rs` (19 KB); exercised by every test |
| Parser | IAV | `parser.rs` (70 KB); grammar `specifications/nxl-grammar.ebnf`; 1,365 tests |
| AST | IAV | `ast.rs` (8.7 KB) |
| HIR / semantic analysis | IBPV | `hir.rs` (30 KB); `type_system_baseline_tests.rs`, `inference_tests.rs` |
| NIR / lowering | IBPV | `nir.rs` (499 KB) - the largest module; `nir_validation_tests.rs` |
| Type checking and diagnostics | IBPV | `diagnostic.rs`, `docs/26-diagnostics.md`; no golden diagnostic suite |
| Module resolution | IAV | `project.rs`; diamond/circular import tests in `language_frontend_tests.rs` |
| Multi-file projects | IAV | `compile_project` + `project_tests`; CR.9 multi-file VM/JS parity test |
| VM execution | IAV | `vm.rs`; authoritative runtime; full workspace suite |
| Backends | PI | JS `backend.rs:24/30` (refuses async and C-ABI, documented); native `backend.rs:46` (Rust source, straight-line only per `docs/platform-support.md`); WASM `wasm_backend.rs:51/57` (many `unsupported(...)` rejections) |
| Error handling | IBPV | Diagnostics carry codes; `try/catch` in language; redaction in `security.rs` |
| Memory / resource management | PI | No VM fuel/memory accounting found; non-cancellable blocking work (see V1 records) |
| Package resolution | PI | `pkg.rs`: local/path and local-directory registry only; live registry NI |

**Conclusion:** the language architecture is coherent and extensible (source -> AST -> HIR -> NIR -> multiple emitters with one authoritative VM), but NIR's size and the absence of an executable conformance matrix are the main structural risks.

## 3. B. Runtime and execution model

| Item | Status | Evidence |
|---|---|---|
| VM execution | IAV | `vm.rs`; `Value` at `vm.rs:1950`; `execute` `:3775`; `execute_handler` `:3818` |
| JavaScript backend | IBPV | Refusals documented; executed through `runtime.rs` (Node) |
| Native backend | PI | Emits Rust source only for a limited subset |
| WebAssembly backend | PI | Experimental; subset with loud refusals |
| Execution-context propagation | IAV (VM + concurrency spawn; NUF end to end) | Programme C1/V1 remediation; CI green on `5f957c3` |
| Thread/task handling | IBPV | OS-thread tasks (`concurrency.rs:144-159`), `TaskGroup`, actor mailbox, channels; no true async scheduler (module doc) |
| Async/await semantics | IBPV | NXL `spawn`/`await` over OS threads; no cooperative scheduler |
| Resource limits | PI | HTTP body limit 2 MB and 30 s timeout (C1); no VM instruction/memory budget |
| Timeout and cancellation | PI | Timeout bounds the response, not blocking work (`handler.rs:241-260`) |
| Error propagation | IBPV | Task failures propagate at join; structured reaper in `Vm::run` |
| Runtime isolation | PI | `security::Capabilities` exists but is not enforced anywhere |
| Cross-backend parity | PI | Manual parity tests; no harness (C2-01-T2) |

V1 limitations and C2 decision (see `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md`):
- NXL `std::fs` integration - **address in C2** (C2-01-T1).
- External-library/FFI threads - **defer**; document the boundary (C2-01-T8).
- Non-cancellable blocking execution - **address as a design task** (C2-01-T5), not a speculative code change.
- Timeout restoration verification - **address with tests** in C2-01-T5.
- Filesystem TOCTOU - **defer** with documentation; needs platform-specific APIs.

## 4. C. NUF

| Capability | Status | Evidence |
|---|---|---|
| HTTP server (axum/tokio) | IAV | `nuf.rs`, `web.rs`; CI tests |
| Routing | IAV (GET/POST) | `web.rs:755-817`, `nuf.rs:709-718` |
| PUT/PATCH/DELETE | NI | No `put`/`patch`/`delete` in `compiler/src` |
| Request/response handling | IBPV | Extractors, JSON/text/redirect responses |
| Middleware | PI | CORS + logging (`nuf.rs:806-812`); no configurable pipeline |
| Body limits | IAV | C1: `DefaultBodyLimit` 2 MB, 413 |
| Timeouts | IAV (response bound) | C1: 30 s middleware, 504; non-cancelling documented |
| Sessions | PI | In-memory, CSPRNG tokens, 8 h/30 min/10k (C1); no persistence; no cookie emission |
| AuthN / AuthZ | IBPV | Argon2id users in memory; `auth_guard`; no persisted users/RBAC |
| CSRF | IBPV | Token + constant-time check; double-submit wiring |
| Cookies | PI | Framework reads `nxl_session`; never sets cookies |
| WebSockets | IBPV | Echo + broadcast handlers; no auth/backpressure |
| OpenAPI | IBNV | Generated from operations; accuracy not verified |
| Static files | IAV | `public/` with canonicalized confinement |
| Template rendering | IAV | `html.rs`, `.nxlhtml` pages/layouts |
| DB integration | IBPV | `std.db` through NDB (SQLite verified locally) |
| Background tasks | PI | In-memory queue |
| Rate limiting | NI | `security::RateLimiter` unwired |
| Observability | PI | Request logger only; no metrics/tracing |

## 5. D. NDB

| Item | Status | Evidence |
|---|---|---|
| SQLite | IAV (local) | rusqlite bundled; P15 and ndb tests |
| PostgreSQL | IBPV | Driver code `ndb.rs:304-317`; no live-server tests in CI |
| MySQL | IBPV | Driver code; no live-server tests |
| MariaDB | IBPV | Driver code; no live-server tests |
| Connection pool | IAV (mechanism) | Bounded pool `ndb.rs:924-1050`; no stress test |
| Transactions / rollback | IBPV | Tests in `programme_b_p15_tests.rs`; driver-specific rollback unverified |
| Pool exhaustion | IAV (code) | Explicit error on exhaustion; untested under load |
| Query parameterisation | IAV | Typed params in query builder |
| Migrations / audit | IBPV | SQLite verified; other drivers unverified |
| Schema inspection | UNK | Not assessed |
| Error mapping | IBPV | `db_error` mapping; cross-driver variance unverified |
| Backup / restore | UNK | Docs exist (`docs/23-ndb-backup-restore.md`); implementation not verified |
| Concurrency | IBPV | Pool is thread-safe by construction; stress evidence absent |
| Secrets management | PI | `[database]` config; environment variables; no secret store |

## 6. E. Standard library

Namespaces (from `stdlib.rs` dispatch): collections, strings, math, env, process, json, time, fs, http, crypto, networking, nuf, db, concurrency, testing.

| Aspect | Status | Notes |
|---|---|---|
| Completeness | PI | HTTP is plaintext only; `std::fs` is a registry module not callable from NXL (existing test asserts NXL2002); no regex/datetime/random namespaces observed |
| Consistency | IBPV | Namespace dispatch uniform; some modules Rust-API-only |
| Security | IBPV | SSRF/FS policy in VM (C1); `process` unrestricted by design; crypto helpers present |
| Documentation | PI | `docs/04` is an implemented subset; `specifications/standard-library.md` exists |
| Backend parity | PI | JS backend implements a subset; several namespaces VM-only |
| API stability | UNK | No compatibility policy |
| Test coverage | IBPV | 1,365 tests overall; per-namespace coverage not measured |

## 7. F. Specification and conformance

| Item | Status |
|---|---|
| Grammar (`specifications/nxl-grammar.ebnf`) | Present; not mechanically tied to the parser |
| Language reference (`docs/04`) | "Implemented subset"; IBPV |
| Full specification (`specifications/language-specification.md`) | Present; design-level; not reconciled with docs/04 |
| Conformance matrix (`specifications/language-conformance.md`) | Present with status vocabulary and deferrals; **not executable** |
| Diagnostic consistency | IBPV; no golden tests |
| Examples | 11 example projects; small |
| Feature support declarations | PI; backend differences documented in `docs/platform-support.md` |
| Version compatibility | NI |

## 8. G. CLI and developer tooling

Command surface from `cli.rs:797-870`: `new`, `init`, `run`, `build`, `check`, `dev`, `fmt`, `lint`, `clean`, `test`, `repl`, `debug`, `docs`, `doctor`, `install`, `add`, `remove`, `update`, `audit`, `tree`, `publish`, 8 `db:*`, 4 `make:*`, `serve`, `bridge`, `ide`, `bench`, `lsp`, `platforms`, `version`, `help`.

| Aspect | Status |
|---|---|
| Command dispatch | IAV (all listed commands dispatched) |
| Per-command depth | IBPV (each has tests in `cli_smoke_tests.rs` etc. but not uniformly) |
| Package manager | PI: manifest/lockfile/SHA-256 integrity; local registry only |
| Publishing | PI: writes to a local directory registry (`pkg.rs:1038-1146`) |
| Advertised-vs-actual mismatch | Not found in CLI help; one mismatch exists in `nuf.rs` header ("verbs IMPLEMENTED" while only GET/POST are routed) |
| Documentation | `docs/03-cli-reference.md`, `NXL_CLI_QUICK_REFERENCE.md` |

## 9. H. Application development ecosystem

| Target | Status | Evidence |
|---|---|---|
| Web applications | PI | NUF + examples (`blog`, `api`, `task-management-api`) |
| REST APIs | PI | GET/POST only weakens REST completeness |
| Database-backed systems | PI | NDB works on SQLite locally |
| Authentication systems | PI | In-memory auth; no persistence/RBAC |
| School management system | NI | No such reference application |
| E-commerce system | NI | No payments/cart/order subsystem |
| Enterprise management | NI | No RBAC storage, audit log, or reference app |
| Mobile applications | PI | Android only: Gradle generation, APK build; on-device launch unverified (`docs/platform-support.md:75`); iOS NI (`mobile.rs:34`) |
| Desktop applications | NI | `nui.rs:21` desktop adapter NOT IMPLEMENTED |
| CLI applications | IBPV | `nxlc` itself is a substantial CLI application |

## 10. I. Quality assurance and release engineering

| Area | Status | Evidence |
|---|---|---|
| Unit tests | IAV | 58 lib unit tests |
| Integration tests | IAV | 50 test files; 1,365 total |
| Cross-platform tests | IAV (job level) | CI run `51411178335` attempt 3 green on 3 OSes |
| Regression tests | IBPV | Many; no dedicated regression corpus |
| Conformance tests | NI | Matrix not executable |
| Security tests | PI | `security_tests.rs`, web adversarial tests; no fuzzing in CI |
| Performance benchmarks | PI | `perf.rs`, `bench` command; no CI tracking |
| Coverage | NI | No coverage tooling |
| CI reliability | IBPV | Green, but pre-existing flakes documented (web harness close race, `http_tests` port reuse, NLS stdio once) |
| Dependency audit | IAV | `cargo audit` in CI and locally |
| Release packaging | IAV | `release.yml` matrix packaging with artifact self-test |
| Installation verification | IBPV | `verify-install` on the runner; no clean-machine test |
| Signing | NI | SHA-256 sums only |
| Reproducible builds | NI | Not assessed as implemented |
| Documentation consistency | PI | Stale platform tier matrix; NUF header mismatch; staging/legacy docs |

## 11. Summary counts

| Status | Count (approximately, across sections 2-10) |
|---|---|
| IAV | 18 |
| IBPV | 30 |
| IBNV | 2 |
| PI | 24 |
| NI | 14 |
| UNK | 5 |

These counts are indicative of breadth, not a scoring system: the project is broadly implemented with uneven verification.
