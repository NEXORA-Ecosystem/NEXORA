# Programme C2 Phase 2 Current State Assessment

**Programme:** NEXORA Programme C2 | **Phase:** Phase 2 - Runtime Foundation Completion (WS-01)  
**Authorisation:** Assessment and planning only  
**Repository state:** `main` at `d29f131`, aligned with `origin/main`  
**Final decision:** State recorded; implementation unauthorised pending owner approval

---

## 1. REPOSITORY BASELINE

### 1.1 Path and Branch
- **Working directory:** `C:\xampp\htdocs\nxl`
- **Git branch:** `main`
- **HEAD SHA:** `d29f131b3345a36a1609633a16a7f2f45ad0066d` (`d29f131`)
- **`origin/main`:** `d29f131b3345a36a1609633a16a7f2f45ad0066d` (in sync; `git ls-remote origin refs/heads/main` matches)
- **Remote synchronisation:** `## main...origin/main`, no ahead/behind divergence.

### 1.2 Working-Tree Status
- **No modified or staged tracked files.**
- **Untracked files:** 
  - 7 Programme C2 initiation reports (unchanged from initiation assessment).
  - `PROGRAMME_C2_PHASE_1_FINAL_CLOSURE_VERIFICATION_REPORT.md` (uncommitted, written locally per Task 4).
  - `PROGRAMME_C2_PHASE_1_COMPLETION_REPORT.md` (tracked, committed in Phase 1 closure commit `d29f131`).
  - `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` (tracked, committed in Phase 1 closure commit `d29f131`).
- **Eight preserved Programme C2 initiation reports:** All intact; titles and byte sizes verified; no unintended files committed.
- **`git status --porcelain=v1 -b` output:**
  ```
  ## main...origin/main
  ?? PROGRAMME_C2_ACCEPTANCE_AND_RELEASE_CRITERIA.md
  ?? PROGRAMME_C2_CURRENT_STATE_AUDIT.md
  ?? PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md
  ?? PROGRAMME_C2_MASTER_INITIATION_REPORT.md
  ?? PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md
  ?? PROGRAMME_C2_TECHNICAL_ARCHITECTURE_ASSESSMENT.md
  ?? PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md
  ?? PROGRAMME_C2_PHASE_1_FINAL_CLOSURE_VERIFICATION_REPORT.md
  ```

### 1.3 Complete File Inventory (Phase 2 Assessment Scope)
**Tracked files modified only in Phase 1 closure:**
- `PROGRAMME_C2_PHASE_1_COMPLETION_REPORT.md` (commit `d29f131`)
- `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` (commit `d29f131`)

**Seven untracked initiation reports (preserved, unmodified):**
1. `PROGRAMME_C2_ACCEPTANCE_AND_RELEASE_CRITERIA.md` (6696 bytes)
2. `PROGRAMME_C2_CURRENT_STATE_AUDIT.md` (12748 bytes)
3. `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md` (15353 bytes)
4. `PROGRAMME_C2_MASTER_INITIATION_REPORT.md` (10636 bytes)
5. `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md` (8081 bytes)
6. `PROGRAMME_C2_TECHNICAL_ARCHITECTURE_ASSESSMENT.md` (8445 bytes)
7. `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md` (5831 bytes)

**New report (this assessment, local, uncommitted):**
- `PROGRAMME_C2_PHASE_2_CURRENT_STATE_ASSESSMENT.md` (written locally; will remain uncommitted per Task 4).

---

## 2. PHASE 1 HANDOVER: IMPLEMENTED AND DEFERRED

### 2.1 Phase 1 Objectives (Fulfilled)
- **C2-04-T1:** Authoritative specification reconciliation with implemented/design split across `specifications/language-specification.md`, `specifications/language-conformance.md`, `docs/04-language-reference.md` and `specifications/nxl-grammar.ebnf`. Every "implemented" row names its test.
- **C2-04-T2:** Executable conformance matrix harness encoded as data (`compiler/tests/conformance_tests.rs`) consuming the matrix and asserting: positive output on the VM, negative rejection with exact diagnostic code, backend-specific outcomes where declared.
- **C2-04-T5:** Backend capability matrix published as data (`specifications/backend-capability-matrix.md`) with per-backend status (run/compile/diverges/n/a) and harness consistency test (`the_documented_matrices_match_this_harness`).

### 2.2 Phase 1 Delivered Files (5 in-scope + 2 closure)
| File | Phase 1 Change | Purpose |
|---|---|---|
| `compiler/tests/conformance_tests.rs` | new | 44 permanent `LC-###` rows; matrix data; doc-consistency gate; 4 negative self-tests |
| `specifications/language-conformance.md` | updated | Implemented/design split, LC-024 known divergence, permanent ID appendix |
| `specifications/language-specification.md` | updated | Explicit design-only status banner |
| `docs/04-language-reference.md` | updated | Implemented-subset status banner; matrix wins on disagreement |
| `specifications/backend-capability-matrix.md` | new | Published VM/JS/WASM/Native per-backend status table |
| `PROGRAMME_C2_PHASE_1_COMPLETION_REPORT.md` | new | Local validation record (untracked) |
| `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` | updated | Status changed to ACCEPTED with CI evidence (tracked) |

### 2.3 No Phase 1 Production Changes
- **No production source file changed.**
- **No dependency, lockfile, CI workflow or release file changed.**
- **Existing `module_3_1_a5_tests.rs` and all other tests remain untouched.**
- **Workspace suite remained green:** 54 targets, 1376 passed, 0 failed, 0 ignored (exit 0).
- **`cargo fmt`, `cargo clippy -D warnings`, `cargo audit --no-fetch` all exit 0** on Windows MSVC.

### 2.4 Phase 1 Accepted Exceptions (Deferred to Later Phases)
- **LC-024** (conditional expression JS divergence): VM prints `1`; JavaScript emits result variable with `let` inside the `if` branch → `ReferenceError`, empty stdout. Locked as `diverges` in matrix; fix belongs to WS-01, not authorised in Phase 1.
- **JS backend subset:** Several namespaces VM-only (math, http, etc.); `javascript_rows_agree_with_the_vm` skips only when `Runtime::node_available()` is false.
- **WASM/Native compile-only:** LC-030, LC-054 declared `compile`; no execution runtime in toolchain.
- **`security::Capabilities` unenforced:** Defined but no call sites outside `security.rs`.
- **`std::http` plaintext only:** No TLS; explicit TLS-not-supported error at `stdlib.rs:1569-1573`.
- **In-memory sessions/users:** No persistence, no cookie emission; CSPRNG tokens, 8 h absolute/30 min idle/10k cap (C1).
- **FFI-thread context boundary:** Threads created by FFI or external libraries do not inherit execution context (SR-C2-05, Medium).
- **Filesystem TOCTOU:** Symlink swapped between check and use can escape confined root (SR-C2-06, Medium).
- **Pre-existing test flakes:** Web harness Windows close race; `http_tests` port-reuse flake; NLS stdio empty response once.
- **No TLS client, no live registry, no package signing, no coverage, no reproducible builds, no desktop adapter, no iOS, no Android on-device.**

### 2.5 Phase 1 Residual Technical Debt (Carried into C2)
- NIR monolith (499 KB) — hard to navigate, review, extend.
- Backend capability sets live in code paths, not data — no way to generate parity tests or support tables from one source.
- No VM fuel/memory accounting — blocking work can consume CPU/memory until response timeout.
- Capability model unenforced — security posture depends on policy thread-locals, not sandbox.
- Server state in memory — restart loses users/sessions; no horizontal scaling.
- HTTP method surface limited to GET/POST — REST completeness gap.
- No live database test matrix — only SQLite verified; network engines unverified.
- No coverage, signing or reproducible-build evidence.
- Documentation/evidence drift — `platforms.rs` tiers vs green CI; NUF header verbs claim.
- `nir.rs` size and absence of executable conformance matrix before Phase 1.

---

## 3. CURRENT TECHNICAL STATE ASSESSMENT

### 3.1 Core Language and Runtime (from Technical Architecture Assessment)

| Component | Status | Evidence |
|---|---|---|
| Lexer | IAV | `lexer.rs` (19 KB); exercised by every test |
| Parser | IAV | `parser.rs` (70 KB); grammar `specifications/nxl-grammar.ebnf`; 1,365 tests |
| AST | IAV | `ast.rs` (8.7 KB) |
| HIR / semantic analysis | IBPV | `hir.rs` (30 KB); `type_system_baseline_tests.rs`, `inference_tests.rs` |
| NIR / lowering | IBPV | `nir.rs` (499 KB) — largest module; `nir_validation_tests.rs` |
| Type checking and diagnostics | IBPV | `diagnostic.rs`, `docs/26-diagnostics.md`; no golden diagnostic suite |
| Module resolution | IAV | `project.rs`; diamond/circular import tests in `language_frontend_tests.rs` |
| Multi-file projects | IAV | `compile_project` + `project_tests`; CR.9 multi-file VM/JS parity test |
| VM execution | IAV | `vm.rs`; authoritative runtime; full workspace suite |
| Backends | PI | JS `backend.rs:24/30` (refuses async and C-ABI, documented); native `backend.rs:46` (Rust source, straight-line only per `docs/platform-support.md`); WASM `wasm_backend.rs:51/57` (many `unsupported(...)` rejections) |
| Error handling | IBPV | Diagnostics carry codes; `try/catch` in language; redaction in `security.rs` |
| Memory / resource management | PI | No VM fuel/memory accounting found; non-cancellable blocking work (see V1 records) |
| Package resolution | PI | `pkg.rs`: local/path and local-directory registry only; live registry NI |
| Cross-backend parity | PI | Manual parity tests; no harness (C2-01-T2) |

### 3.2 Runtime and Execution Model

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

### 3.3 NUF Web Framework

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

### 3.4 NDB Database Subsystem (from NDB Inspection Agent — Completed)

| Topic | Status | Evidence |
|---|---|---|
| SQLite driver | **IMPLEMENTED AND VERIFIED** (SQLite only) | `ndb.rs:9, 31, 226-231, 293-303, 1206-1265`; `rusqlite` bundled; exercised across all test files (migrations, CRUD, transactions, CLI, HTTP, pooling, backup simulation). |
| PostgreSQL driver | **IMPLEMENTED BUT NOT VERIFIED** | `ndb.rs:10, 178-183, 186-194, 206-211, 215-221, 226-231, 304-314, 366-378, 400-407, 447-458, 474-484, 551-557, 601-604, 636-639, 657-660, 672-677, 712-735, 1069-1072, 1119-1123, 1137-1139`; `Cargo.toml:16`. Only `Driver::from_name` tested (`ndb_tests.rs:272-293`). No server, no connection test. |
| MySQL driver | **IMPLEMENTED BUT NOT VERIFIED** | `ndb.rs:11, 180-183, 249-262, 226-231, 315-328, 379-395, 408-412, 459-467, 485-493, 558-568, 605-608, 640-649, 661-662, 678-682, 736-756, 1073-1076, 1102-1107, 1124-1126, 1140-1142`; `Cargo.toml:15`. Only name recognition tested. |
| MariaDB driver | **IMPLEMENTED BUT NOT VERIFIED** | `ndb.rs:11, 182, 191, 201, 219, 230, 315-328` (returns distinct `Backend::MariaDb(mysql::Conn)` variant but executes identical `mysql::Conn` path); `maintenance_client` returns `Backend::Mysql` even for MariaDb (459-467). Only name recognition tested. No MariaDB-specific behaviour or test. |
| Connection pooling | **IMPLEMENTED BUT PARTIALLY VERIFIED** (SQLite, sequential only; not wired into runtime) | `ndb.rs:924-1053`: `ConnectionPool` with `Mutex<Vec<Backend>>`, `AtomicUsize`, lazy creation up to `max_size`, `get()` 10s wait deadline + 5ms poll (972-1000), `PooledConnection` returns on `Drop` (1047-1053). Verified by single-threaded reuse/bounding test (`ndb_tests.rs:443-478`). **Not used by `std::db`** or CLI; grep shows `ConnectionPool` only in `ndb.rs`. No multi-thread contention, exhaustion, stale-connection, or non-SQLite pool test. Check-then-act race at `ndb.rs:977-978`. |
| Transactions | **IMPLEMENTED AND VERIFIED (SQLite)**; **IMPLEMENTED BUT NOT VERIFIED (PG/MySQL/MariaDB)**; **PARTIALLY IMPLEMENTED (public API / `std::db`)** | `ndb.rs:833-851` (`Database::with_transaction`, private), `1055-1146` (`DatabaseTransactions` enum for Sqlite/Postgres/Mysql), `1556-1572` (public SQLite-only `ndb::transaction`); used by `migrate` (1369-1373), `rollback` (1420-1424), `run_seeders` (1528), `run_factory` (1545). Verified on SQLite: `ndb_tests.rs:48-74, 228-252`; `example_tests.rs:52-73`; `phase_3_task_api_tests.rs:399-492`. `std::db` has **no transaction builtin** — only raw SQL. `DatabaseTransactions` exposes no parameterized user query methods (only `exec_batch`, `insert_record`, `delete_record`). |
| Migrations (up/down, batches, rollback, refresh/fresh, seed, factories, audit) | **IMPLEMENTED AND VERIFIED (SQLite)**; **IMPLEMENTED BUT NOT VERIFIED (PG/MySQL/MariaDB)** | `ndb.rs:474-537, 1267-1508, 1763-1792`; CLI dispatch `cli.rs:734-752, 2800-2978`, `main.rs:470-568`. SQLite verified in `ndb_tests.rs:29-135, 480-519`, `backend_wiring_tests.rs:119-313`, `phase_3_task_api_tests.rs:379-397`, `example_tests.rs:21-50`. No migration locking against concurrent runners; `make_migration` timestamp is second-granular (`ndb.rs:1765-1773`); shipped example migrations are SQLite-specific (`AUTOINCREMENT`, `datetime('now')`). |
| Query safety — value parameterisation | **IMPLEMENTED AND VERIFIED (SQLite)**; **IMPLEMENTED BUT NOT VERIFIED (server drivers)** | `ndb.rs:594-628, 665-758, 760-801, 1574-1672, 1718-1760`; `stdlib.rs:2502-2517, 2543-2561`; `nir.rs:11807`; `handler.rs:48-56` (generic 500 + diagnostic redaction). SQLite injection regression test (`ndb_tests.rs:183-226`) (`' OR '1'='1` stays data). |
| Query safety — SQL injection defences overall / identifier safety | **PARTIALLY IMPLEMENTED** | `quote_ident` exists at `ndb.rs:215-221` but used **only** for `CREATE/DROP DATABASE` (405, 410, 429, 434) and does not escape embedded quotes. Table/column/select/order-by identifiers interpolated raw: `ndb.rs:789-831` (`insert`/`update`/`delete`), `1624-1663` (`Query::where_eq`, `order_by`, `to_sql_for`), `1718-1760` (`Query::insert/update/delete`). Raw SQL text accepted by `exec`, `query_rows`, `exec_multi` (`ndb.rs:654-758`) and `std.db.script` (`stdlib.rs:2566-2570`). `split_sql_statements` naively splits on `;` (`ndb.rs:249-255`), breaking on semicolons inside string literals/comments for MySQL/MariaDB batches (257-262, 1102-1107). No identifier-injection test exists. |
| Error handling | **PARTIALLY IMPLEMENTED / IMPLEMENTED BUT PARTIALLY VERIFIED** (SQLite + CLI/handler only; framework-wide DB error safety explicitly open) | `NdbError` codes `NDB14001..NDB14006` at `ndb.rs:37-85`; CLI mapping/redaction `cli.rs:2802-2819`; generic 500 + redaction `handler.rs:48-56`, `security.rs:284-338`; `std::db` `NXL11019` at `stdlib.rs:2490-2496`. Verified: `ndb_tests.rs:254-270`, `backend_wiring_tests.rs:288-306`, `phase_3_task_api_tests.rs:437-438`, `security_tests.rs:85-103`. Gaps: `From<postgres::Error>`/`From<mysql::Error>` collapse all errors to `NdbError::Connect` (`ndb.rs:63-72`); audit-log failures swallowed via `let _ =` (1376, 1381, 1427, 1432); `security::redact` is keyword-line-based so a credential-bearing URL without a secret keyword is not guaranteed redacted. |
| Backup and restore | **NOT IMPLEMENTED as an NDB feature**; **PARTIALLY IMPLEMENTED (SQLite manual procedure + test only)**; **NOT IMPLEMENTED (all server drivers / online PITR)** | No `backup`/`restore` functions in `ndb.rs` (1-1817) and no CLI commands in `cli.rs:734-752, 2800-2978`. Manual SQLite file-copy procedure (`docs/23-ndb-backup-restore.md:1-61`, explicitly SQLite-only, stop writers, copy `-wal`/`-shm`, no scheduler/retention/encryption at 56-61). Test simulates `fs::copy` (`phase_4r_ndb_sqlite_tests.rs:25-66`). P4R report: "No backup CLI command added" (line 58), "Partially addressed (SQLite only)" (line 98). |
| Concurrency | **IMPLEMENTED BUT PARTIALLY VERIFIED** (sequential SQLite only; concurrency hazards present) | Pool primitives `ndb.rs:931-938, 972-1000`; `std::db` global `Mutex<BTreeMap<i64, Database>>` held for entire query/execute (`stdlib.rs:2470-2488, 2546-2561` → serialises all DB work, no pooling); monotonic handle IDs fix CR2 (`stdlib.rs:2475-2500`, `CR2_DATABASE_HANDLE_REMEDIATION_REPORT.md:4-18`). SQLite enables only `foreign_keys=ON` (`ndb.rs:301`); no `busy_timeout`/WAL; `unchecked_transaction` (1068, 1561) does not check for active tx. CR2 report: "No dedicated concurrent stress test added. Handle lifecycle not exhaustively proven" (line 28). Pool check-then-act race `ndb.rs:977-978`; `PooledConnection::drop` returns possibly dirty/aborted connections without health check (1014-1018, 1047-1053). |
| Production configuration | **PARTIALLY IMPLEMENTED**; **NOT VERIFIED for non-SQLite** | `DatabaseConfig` `ndb.rs:89-174` (`driver, path, host, port, user, password, dbname`); manual line parser 116-150; `load` 152-156; default port 5432 / user `root` (100-112), mysql/mariadb port auto-switch to 3306 (145-148). Docs: `docs/24-nxl-toml.md:158-170`, `docs/06-ndb.md:3-13`, `dist/PRODUCTION_READINESS.md:21`, `PRODUCTION_READINESS.md:100` ("Live multi-driver matrix depends on the environment"). **Absent:** TLS config (`postgres::NoTls` hardcoded at `ndb.rs:310, 455`), env-var / `DATABASE_URL` support, pool sizing in `nxl.toml`, connect/statement/idle timeouts, retries, read replicas, migration lock. Password stored plaintext in `nxl.toml`; `display_target` omits password (`ndb.rs:167-173`). |
| Connection strings / URLs | **IMPLEMENTED BUT NOT VERIFIED** (server drivers); **PARTIALLY IMPLEMENTED** (no URL encoding / TLS / env variants) | Postgres libpq keyword/value string `ndb.rs:304-313` (`host=... port=... user=... password=... dbname=...`); maintenance string to `dbname=postgres` (451-456). MySQL/MariaDB URL `mysql://{}:{}@{}:{}/{}` (316-322) and maintenance `mysql://{}:{}@{}:{}` (460-465). No percent-encoding of user/password; `mysql::Conn::ping()` once at connect only (323). CLI redacts driver errors (`cli.rs:2806-2819`) with heuristic `security::redact` (`security.rs:286-318`). |
| Timeouts | **PARTIALLY IMPLEMENTED** (pool wait only); **NOT IMPLEMENTED** (DB connect, statement, idle, health-check timeouts) | Only DB-side timeout is `ConnectionPool::get` 10-second acquisition deadline with 5ms polling (`ndb.rs:988-999`). HTTP-side bound is `HANDLER_TIMEOUT` 30s (`handler.rs:46, 59-61`). No timeout fields in `DatabaseConfig` (`ndb.rs:89-98`); no driver `connect_timeout`, `statement_timeout`, `lock_timeout`, or idle eviction. |

### 3.5 Language Specification and Conformance

| Item | Status |
|---|---|
| Grammar (`specifications/nxl-grammar.ebnf`) | Present; not mechanically tied to the parser |
| Language reference (`docs/04`) | "Implemented subset"; IBPV |
| Full specification (`specifications/language-specification.md`) | Present; design-level; not reconciled with docs/04 |
| Conformance matrix (`specifications/language-conformance.md`) | Present with status vocabulary and deferrals; **executable** (Phase 1 delivered) |
| Diagnostic consistency | IBPV; no golden tests |
| Examples | 11 example projects; small |
| Feature support declarations | PI; backend differences documented in `docs/platform-support.md` |
| Version compatibility | NI |
| Backend parity | PI | Manual parity tests; harness from Phase 1 (C2-01-T2 pending) |

### 3.6 CLI and Developer Tooling

| Aspect | Status |
|---|---|
| Command dispatch | IAV (all listed commands dispatched) |
| Per-command depth | IBPV (each has tests in `cli_smoke_tests.rs` etc. but not uniformly) |
| Package manager | PI: manifest/lockfile/SHA-256 integrity; local registry only |
| Publishing | PI: writes to a local directory registry (`pkg.rs:1038-1146`) |
| Advertised-vs-actual mismatch | Not found in CLI help; one mismatch exists in `nuf.rs` header ("verbs IMPLEMENTED" while only GET/POST are routed) |
| Documentation | `docs/03-cli-reference.md`, `NXL_CLI_QUICK_REFERENCE.md` |

### 3.7 Application Development Ecosystem

| Target | Status | Evidence |
|---|---|---|
| Web applications | PI | NUF + examples (`blog`, `api`, `task-management-api`) |
| REST APIs | PI | GET/POST only weakens REST completeness |
| Database-backed systems | PI | NDB works on SQLite locally |
| Authentication systems | PI | In-memory auth; no persistence/RBAC |
| School management system | NI | No such reference application |
| E-commerce system | NI | No payments/cart/order subsystem |
| Enterprise management | NI | No RBAC storage, audit log, or reference app |
| Mobile applications | PI | Android only: Gradle generation, APK build; on-device launch unverified; iOS NI (`mobile.rs:34`) |
| Desktop applications | NI | `nui.rs:21` desktop adapter NOT IMPLEMENTED |
| CLI applications | IBPV | `nxlc` itself is a substantial CLI application |

### 3.8 Quality Assurance and Release Engineering

| Area | Status | Evidence |
|---|---|---|
| Unit tests | IAV | 58 lib unit tests |
| Integration tests | IAV | 50 test files; 1,365 total |
| Cross-platform tests | IAV (job level) | CI run `51411178335` attempt 3 green on 3 OSes |
| Regression tests | IBPV | Many; no dedicated regression corpus |
| Conformance tests | NI | Executable matrix delivered in Phase 1 (C2-04-T2) |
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

### 3.9 Summary Status Counts (Indicative Across Sections 2-3)

| Status | Count |
|---|---|
| IAV | 18 |
| IBPV | 30 |
| IBNV | 2 |
| PI | 24 |
| NI | 14 |
| UNK | 5 |

**Interpretation:** The project is broadly implemented with uneven verification. Phase 1 delivered the executable conformance matrix (moving conformance tests from NI to PI). The largest verification gaps are in runtime resource control (W4-W6), server state and HTTP completeness (W7/W8), live database test matrix, and distribution/certification (W9/W11). Phase 2 must address the most impactful of these with bounded source scope.

---

## 4. IDENTIFIED WORKSTREAM DEPENDENCIES

### 4.1 Critical Path Edges (from `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md`)

| Task | Depends on | Why |
|---|---|---|
| C2-04-T2 | C2-04-T1 | The harness needs the reconciled spec |
| C2-04-T3 | C2-04-T2 | Golden diagnostics plug into the harness |
| C2-04-T5 | C2-04-T1 | Matrix derives from the authoritative spec |
| C2-01-T1 | C2-04-T1 | Exposing `std::fs` to NXL must be specified first |
| C2-01-T2 | C2-04-T5 | Parity harness runs the declared matrix |
| C2-01-T4 | C2-01-T1, C2-01-T3 | Capability defaults depend on fs/http surface |
| C2-01-T5 | C2-01-T4 | Cancellation design follows sandbox/runtime decisions |
| C2-01-T6 | C2-01-T5 | Fuel accounting fits the cancellation checkpoints |
| C2-01-T7 | C2-01-T2 | WASM completion verified by the harness |
| C2-02-T1 | C2-04-T1 | Verbs are specified |
| C2-02-T2 | C2-02-T1, C2-03-T1 | Persistence needs routing + live DB tests |
| C2-02-T3 | C2-02-T1 | Rate limiting in the middleware stack |
| C2-02-T9 | C2-02-T1 | OpenAPI reflects final methods |
| C2-03-T1 | C2-03-T1 | Live database services + owner-approved CI change |
| C2-05-T1 | release artifacts | Clean-machine install needs the official archive |
| C2-05-T2 | C2-05-T2 | Signing follows registry protocol |
| C2-06-T1 | C2-02-T2, C2-02-T5 | Enterprise app needs persistent auth and middleware |
| C2-06-T2 | C2-06-T1 | E-commerce builds on the enterprise app |
| C2-06-T5 | C2-06-T4 | Cross-platform mobile needs the iOS path where available |
| C2-07-T1 | C2-07-T1, C2-05-T1 | Release gate needs coverage and clean-machine evidence |
| C2-07-T3 | C2-07-T1, C2-05-T1 | Release gate needs coverage and clean-machine evidence |
| C2-07-T5 | C2-07-T4 | Benchmarks run in expanded CI |

### 4.2 Critical Nodes Requiring Owner Input
- **C2-03-T1** (live database services + owner-approved CI change) — blocker for WS-02/WS-06; needs Docker/container infrastructure or owner-provided DB services.
- **C2-01-T4/T5** (security policy design decisions: SSRF/fs and capability defaults) — owner decisions required before WS-01 runtime work can start.

### 4.3 Parallelisable Tracks (from `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md`)

| Track | Tasks | Can start |
|---|---|---|
| A: Conformance | C2-04-T1..T5 | Phase 1 (completed) |
| B: Runtime security | C2-01-T1..T6 | Phase 2 (after T1/T5 of A) |
| C: Database | C2-03-T1..T5 | Phase 4 (independent; needs services) |
| D: Tooling design | C2-05-T2, T3 | any time (design-only) |
| E: Measurement | C2-07-T1, T4 | any time (T4 needs workflow approval) |
| F: NUF | C2-02-T1, T3, T5 | Phase 3 (T1 needs A) |

**Important:** Do not run B and F simultaneously before C2-02-T1 lands, because both touch `web.rs`/`nuf.rs`; the roadmap orders them.

---

## 5. TECHNICAL DEFICIENCIES REQUIRING PHASE 2 ATTENTION

(from `PROGRAMME_C2_TECHNICAL_ARCHITECTURE_ASSESSMENT.md` and `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md`)

| # | Weakness | Evidence | Consequence | Workstream |
|---|---|---|---|---|
| W1 | `nir.rs` is 499 KB - a monolith | `compiler/src/nir.rs` | Hard to navigate, review and extend; high merge-conflict and regression surface | C2-04 / C2-01 |
| W2 | No executable conformance matrix | Prose only (pre-Phase 1) | "Implemented" defined by scattered tests; backend divergence unmeasured | C2-04 (Phase 1 delivered) |
| W3 | Backend capability sets live in code paths, not data | `backend.rs`, `wasm_backend.rs` refusals | No way to generate parity tests or support tables from one source | C2-01 |
| W4 | Execution model is OS threads, not a scheduler | `concurrency.rs` module doc; `vm.rs:2712` spawn | Thread costs per task; blocking semantics; non-cancellable work | C2-01 |
| W5 | Resource limits at HTTP layer only | `nuf.rs`, no VM fuel/memory budget | Malicious NXL program can consume CPU/memory until response timeout, beyond it | C2-01 |
| W6 | Capability model unenforced | `security::Capabilities` no call sites | Security posture depends on policy thread-locals, not a sandbox | C2-01 |
| W7 | Server state is in memory | `nuf.rs` session/auth stores | Restart loses users/sessions; no horizontal scaling | C2-02 / C2-03 |
| W8 | HTTP method surface is GET/POST | `web.rs:755-817`, `nuf.rs:709-718` | REST completeness gap; documentation overstates | C2-02 |
| W9 | No live registry | `pkg.rs:20`, `763` | Ecosystem distribution blocked | C2-05 |
| W10 | Mobile is Android-only, desktop absent | `mobile.rs:34`, `nui.rs:21` | Application targets limited | C2-06 |
| W11 | Coverage/signing/reproducibility absent | CI workflows, no coverage config | Release cannot be certified; no evidence of test breadth | C2-07 |
| W12 | Stdlib HTTP is plaintext | `stdlib.rs:1569-1573` | Cannot call modern HTTPS APIs | C2-01 |
| W13 | Documentation and evidence drift | `platforms.rs` tiers vs green CI; `nuf.rs` header; many staging reports | Readers cannot tell current from historical status | C2-04 / C2-07 |

**Phase 2 must address the most impactful gaps with bounded source scope.** The recommended primary objective (P2-A: Real Server Integration Verification) addresses W3, W6, W12, and partially W13.

---

## 6. OWNER DECISION GATES (from `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md` and `PROGRAMME_C2_MASTER_INITIATION_REPORT.md`)

| # | Decision | Related Tasks | Status |
|---|---|---|---|
| 1 | Approve Phase 1 (conformance baseline) | C2-04-T1..T5 | **ACCEPTED** (run `51539143940`, 7/7 SUCCESS) |
| 2 | Confirm SSRF/fs and capability defaults before WS-01 runtime work | C2-01-T4 | **PENDING** (owner direction required) |
| 3 | Approve a TLS dependency when C2-01-T3 is proposed | C2-01-T3 | **PENDING** (TLS adds supply chain dependency) |
| 4 | Approve CI workflow changes for DB services / WASM / Windows release / caching (WS-03, WS-07) | C2-03-T1, C2-07-T4 | **PENDING** (owner approval for service containers) |
| 5 | Choose the desktop UI toolkit direction | C2-06-T3 | **PENDING** (owner macOS runner decision) |
| 6 | Choose the registry protocol direction | C2-05-T2 | **PENDING** (owner direction on network registry) |
| 7 | Approve each later phase separately | C2-P3..C2-P7 | **PENDING** (this report's stop condition) |

---

## 7. REMAINING LIMITATIONS AND RESIDUALS

1. **Known JS divergence `LC-024`** (conditional expression): VM prints `1`, JavaScript emits the result variable with `let` inside the `if` branch and fails with `ReferenceError`. Locked as `diverges` in `specifications/backend-capability-matrix.md`; the fix belongs to WS-01 and is not authorised in Phase 1.

2. **Backend declarations are honest, not exhaustive:** only declared rows are executed per backend; `n/a` means not yet declared. WASM and Native are compile-only in the harness (LC-030, LC-054); their execution is covered by their own suites, with the documented WASM scalar-only boundary.

3. **Environment-dependent JS rows:** `javascript_rows_agree_with_the_vm` skips execution only when `Runtime::node_available()` is false; CI provided Node on all three platforms, so no JS execution row was skipped in either CI run.

4. **Local OS coverage:** this Windows host has no Ubuntu or macOS runtime; three-platform verification relies on the GitHub Actions runs already completed (Phase 1 acceptance and closure). Per-test CI logs are not accessible without GitHub authentication; job and step conclusions were verified directly from the public Actions API.

5. **Eight initiation reports remain untracked** in the working tree by design; no commit was made for them beyond Phase 1 closure.

6. **C1/V1 residuals and pending C2 decisions remain open**, including unwired NXL `std::fs`, FFI/external-library threads outside execution-context propagation, blocking work not cancelled on timeout, filesystem TOCTOU, web harness close race, the `http_tests` port-reuse flake, and owner decisions on SSRF/fs and capability defaults, TLS dependency, CI workflow changes, desktop toolkit, registry protocol and each later C2 phase.

7. **No production source file, dependency, lockfile, CI workflow or release file was changed** in Phase 1; this Phase 2 assessment likewise makes no source, test, dependency or workflow changes.

---

## 8. REPOSITORY STATE VERIFICATION (Fresh Inspection)

- **Current branch:** `main`
- **HEAD:** `d29f131b3345a36a1609633a16a7f2f45ad0066d` (`d29f131`)
- **`origin/main`:** `d29f131b3345a36a1609633a16a7f2f45ad0066d` (matches; no ahead/behind)
- **`git ls-remote origin refs/heads/main`:** `d29f131b3345a36a1609633a16a7f2f45ad0066d` (matches)
- **Working tree status:** no modified or staged tracked files; only 7 untracked `PROGRAMME_C2_*.md` initiation reports + this uncommitted assessment + `PROGRAMME_C2_PHASE_1_FINAL_CLOSURE_VERIFICATION_REPORT.md` (uncommitted).
- **Eight preserved initiation reports:** All intact; titles and byte sizes verified; no unintended files committed.
- **No staged files:** `git diff --cached --name-status` empty.
- **No modified tracked files:** `git diff --name-status` empty.
- **No filename conflicts:** The six proposed Phase 2 report filenames all exist as non-conflicting (verified prior to writing).

---

## 9. ACCEPTANCE RECORD FOR THIS ASSESSMENT

This current state assessment:
- **Records the repository baseline** fresh (not inferred from earlier reports).
- **Verifies all eight preserved initiation reports** remain intact and unmodified.
- **Documents the Phase 1 handover** with exact implemented/deferred status.
- **Classifies the current technical state** with file:line evidence and explicit status classifications (IAV/IBPV/IBNV/PI/NI/UNK).
- **Identifies critical workstream dependencies** and owner-decision gates.
- **Does not modify any source code, tests, dependencies, workflows or Git state.**
- **Does not commit, push or publish any files.**
- **Is written locally and uncommitted** per Task 4 mandatory stop condition.

**Prepared for owner review.** Await explicit written approval of Phase 2 scope and implementation prompt.

---