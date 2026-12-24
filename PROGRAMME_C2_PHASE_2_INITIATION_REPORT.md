# Programme C2 Phase 2 Initiation Report

**Programme:** NEXORA Programme C2 | **Phase:** Phase 2 - Runtime Foundation Completion (WS-01)  
**Authorisation:** Assessment and planning only - no source, test, dependency, workflow or Git changes  
**Repository state:** `main` at `d29f131`, aligned with `origin/main`, 8 preserved untracked initiation reports intact  
**Final decision:** Phase 2 scope established; implementation unauthorised pending owner approval

---

## 1. MANDATE AND SCOPE

This report establishes the Phase 2 technical baseline and proposes a primary objective for Programme C2 Phase 2. No implementation has been started; this is assessment and planning only.

### 1.1 Phase Identifier and Title
- **Phase identifier:** C2-P2
- **Phase title:** Runtime Foundation Completion
- **Authorisation level:** ASSESSMENT AND PLANNING ONLY
- **Mandatory stop condition:** Do not implement Phase 2, start WS-01, fix LC-024, commit or push any files after completing the six required reports.

### 1.2 Objectives of this Report
1. Verify the accepted Phase 1 baseline and current repository state.
2. Review Phase 1 handover: implemented functionality, deferred items, and outstanding technical debt.
3. Assess the current technical state against Phase 2 candidate workstreams.
4. Recommend one coherent primary Phase 2 objective.
5. Define the six required Phase 2 reports with their exact scopes.
6. Record explicit prohibitions and preservation rules.
7. Submit for owner review and explicit written approval.

---

## 2. ACCEPTED BASELINE — PROGRAMME C2 PHASE 1

### 2.1 Phase 1 Acceptance Evidence
- **Implementation commit:** `9c7f10142cb625ffd93fe377a65faf188657f142` (`9c7f101`)
- **Implementation CI:** run `51539143940`, attempt 1, conclusion `success`, 7/7 jobs SUCCESS (build, fmt, clippy, dependency-audit, Ubuntu, Windows, macOS tests)
- **Documentation closure commit:** `d29f131b3345a36a1609633a16a7f2f45ad0066d` (`d29f131`)
- **Closure CI:** run `51540479306`, attempt 1, conclusion `success`, 7/7 jobs SUCCESS (all three platforms + build, fmt, clippy, dependency-audit)
- **All seven Phase 1 acceptance criteria PASS** (§9 of `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md`)

### 2.2 Delivered Files (Phase 1 scope only)
| File | Change | Purpose |
|---|---|---|
| `compiler/tests/conformance_tests.rs` | new | 44 permanent `LC-###` rows, data-driven harness, doc-consistency gate, 4 negative self-tests |
| `specifications/language-conformance.md` | updated | Implemented/design split, LC-024 known divergence, ID appendix |
| `specifications/language-specification.md` | updated | Explicit design-only status banner |
| `docs/04-language-reference.md` | updated | Implemented-subset status banner |
| `specifications/backend-capability-matrix.md` | new | Published VM/JS/WASM/Native per-backend status table |
| `PROGRAMME_C2_PHASE_1_COMPLETION_REPORT.md` | new | Local validation record |
| `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` | updated | Status changed to ACCEPTED with CI evidence |

### 2.3 No Phase 1 Changes
- **No production source file changed** (per phase policy).
- **No dependency, lockfile, CI workflow or release file changed.**
- **Eight untracked Programme C2 initiation reports preserved** unchanged.
- **`LC-024`** (conditional expression JS divergence) locked as `diverges` for WS-01, no production code modified.

### 2.4 Technical Baseline from Phase 1
- Compiler pipeline: lexer → parser → AST → HIR → NIR → backends (VM/JS/WASM/Native).
- VM is the authoritative runtime; three backends emit from NIR with loud refusals.
- 13-namespace standard library; 1,365 integration tests across 53 workspace targets.
- `security::Capabilities` exists but is unenforced; `std::http` plaintext only.
- Sessions/users in-memory only; no capability sandbox; no TLS client.
- Repository-wide: `cargo fmt`, `cargo clippy -D warnings`, `cargo audit --no-fetch` all exit 0 on Windows MSVC.
- Full workspace: 54 targets, 1376 passed, 0 failed, 0 ignored (exit 0).
- Three-platform CI green on the acceptance commit (`9c7f101`, `51539143940`).

---

## 3. REPOSITORY STATE AND PROTECTION

### 3.1 Current State
- **Branch:** `main`
- **HEAD:** `d29f131b3345a36a1609633a16a7f2f45ad0066d` (`d29f131`)
- **`origin/main`:** `d29f131b3345a36a1609633a16a7f2f45ad0066d` (in sync; no ahead/behind)
- **Working tree:** no modified or staged tracked files.
- **Untracked files:** 7 Programme C2 initiation reports + `PROGRAMME_C2_PHASE_1_FINAL_CLOSURE_VERIFICATION_REPORT.md` (uncommitted).
- **Eight preserved initiation reports:**
  1. `PROGRAMME_C2_ACCEPTANCE_AND_RELEASE_CRITERIA.md` (untracked, 6696 bytes)
  2. `PROGRAMME_C2_CURRENT_STATE_AUDIT.md` (untracked, 12748 bytes)
  3. `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md` (untracked, 15353 bytes)
  4. `PROGRAMME_C2_MASTER_INITIATION_REPORT.md` (untracked, 10636 bytes)
  5. `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md` (untracked, 8081 bytes)
  6. `PROGRAMME_C2_TECHNICAL_ARCHITECTURE_ASSESSMENT.md` (untracked, 8445 bytes)
  7. `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md` (untracked, 5831 bytes)
  8. `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` (tracked, committed in Phase 1 closure, 6491 bytes)

### 3.2 Mandatory Preservation Rules
Preserve all existing reports, especially:
- The seven untracked Programme C2 initiation reports (unchanged, unmodified).
- `PROGRAMME_C2_PHASE_1_FINAL_CLOSURE_VERIFICATION_REPORT.md` (local, uncommitted).
- `PROGRAMME_C2_PHASE_1_COMPLETION_REPORT.md` (tracked).
- `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` (tracked).
- No overwrite, delete, rename, stage or commit any of these files.
- Do not include them in new implementation or documentation changes.

### 3.3 Prohibited Operations (Phase 2 Assessment)
- No source-code modifications.
- No test modifications.
- No dependency upgrades.
- No Cargo manifest or lockfile changes.
- No database changes.
- No CI workflow changes.
- No Git commit or push.
- No merge, rebase, reset or branch changes.
- No deployment or publication.
- No implementation of WS-01.
- No LC-024 remediation.
- No subsequent Programme C2 implementation phase.
- If the working tree contains unexpected changes, document and preserve them.

---

## 4. REVIEW OF PROGRAMME C2 INITIATION DOCUMENTS

### 4.1 Documents Reviewed
1. `PROGRAMME_C_MASTER_ASSESSMENT_REPORT.md` — status vocabulary and risk inventory.
2. `PROGRAMME_C_TECHNICAL_ARCHITECTURE_REVIEW.md` — front-end, VM, backends, NUF, NDB, CLI/registry, test culture.
3. `PROGRAMME_C_IMPLEMENTATION_ROADMAP.md` — C1 task register, C2 task register with all workstreams and dependencies.
4. `PROGRAMME_C_WORKSTREAM_DEPENDENCY_MATRIX.md` — WS-level graph, task-level dependency edges, critical path, parallelisable tracks, environment-blocked items, owner-decision gates.
5. `PROGRAMME_C_SECURITY_AND_RISK_REGISTER.md` — 22 open risks (SR-C2-01..SR-C2-22), severity mapping, treatment tasks by phase.
6. `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md` — mechanical gates (fmt, clippy, audit, focused tests, full workspace, release build, CI), workstream acceptance criteria, release tiers (T0..T3), definition of done.
7. `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md` — C2 phase sequence: WS-04 (Phase 1), WS-01 (Phase 2), WS-02 (Phase 3), WS-03 (Phase 4), WS-05 (Phase 5), WS-06 (Phase 6), WS-07 (Phase 7).
8. `PROGRAMME_C2_MASTER_INITIATION_REPORT.md` — executive summary, handover assessment, architecture maturity table, strengths, technical deficiencies (22 items), security risks (SR-C2-01/02/11 High; SR-C2-03..SR-C2-10 Medium; SR-C2-17/18/19/20/21/22 Low), workstream priorities (WS-04 first, WS-01 second).
9. `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md` — WS-level graph with validation dependencies; critical path (C2-04-T1→C2-04-T2→C2-04-T5→C2-01-T2→C2-01-T7; C2-04-T1→C2-01-T1→C2-01-T4→C2-01-T5→C2-01-T6); critical nodes C2-03-T1 and C2-01-T4/T5; parallelisable tracks A-F; environment-blocked items table.
10. `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md` — 22 open risks (SR-C2-01/02/11 High; SR-C2-03..SR-C2-10 Medium; SR-C2-17/18/19/20/21/22 Low/Informational); no Critical open risk; treatment mapping to C2 phases.
11. `PROGRAMME_C2_ACCEPTANCE_AND_RELEASE_CRITERIA.md` — mechanical gates, workstream acceptance criteria, release tiers (T0 development → T1 alpha → T2 beta/RC → T3 production/1.0), current tier T0 with green 3-OS CI baseline.
12. `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` — Phase 1 scope (C2-04-T1/T2/T5), objectives, file scope (documentation + one new test file only), expected behaviour, regression tests, workspace validation, cross-platform requirements, risks and rollback, acceptance criteria (§9).
13. `PROGRAMME_C2_PHASE_1_COMPLETION_REPORT.md` — delivered files, matrix contents, divergence (LC-024), local MSVC validation, acceptance criteria status, phase boundary.
14. `PROGRAMME_C2_PHASE_1_FINAL_CLOSURE_VERIFICATION_REPORT.md` — closure CI evidence (51540479306, 7/7 SUCCESS), repository state (main at d29f131, 8 preserved initiation reports), acceptance record, programme boundary, remaining limitations.

### 4.2 Phase 1 Handover Assessment Summary
- **Phase 1 objectives:** One authoritative definition of implemented language; executable conformance matrix; published backend capability matrix data.
- **Actual implemented functionality:** 44-row matrix with 28 positive and 16 negative/diagnostic rows across 7 major areas; doc-consistency gate; 4 negative self-tests; per-backend status (run/compile/diverges/n/a).
- **Files changed:** 7 tracked Phase 1 files + 8 untracked initiation reports (preserved).
- **Tests added/modified:** `compiler/tests/conformance_tests.rs` (44 LC-### rows, matrix data, doc-consistency assertions, 4 `#[should_panic]` self-tests). No existing tests modified or removed. Workspace suite (1,365 tests) remained green.
- **CI evidence:** Two CI runs both green — `51539143940` (implementation, 7/7 SUCCESS) and `51540479306` (closure, 7/7 SUCCESS), both on Ubuntu/Windows/macOS.
- **Accepted exceptions:** LC-024 JS divergence locked as `diverges` for WS-01; `n/a` means not-yet-declared; JS rows skip only when `node_available()` is false.
- **Deferred functionality:** All later C2 phases (WS-01 through WS-07); WS-01 runtime gaps (filesystem integration, TLS, capability enforcement, interruptibility, resource accounting, WASM subset completion).
- **Known limitations:** JS backend subset; WASM/Native compile-only; no TLS in `std::http`; unenforced capability sandbox; in-memory sessions; FFI-thread context boundary; filesystem TOCTOU; pre-existing test flakes.
- **Outstanding technical debt:** NIR monolith (499 KB); no executable conformance matrix before Phase 1; backend capability sets live in code paths, not data; no VM fuel/memory accounting; blocking handler work non-cancellable; `security::Capabilities` unenforced; HTTP methods GET/POST only; sessions in-memory; no rate limiting; no WebSocket auth; network DB drivers unverified; no TLS client; no live registry; Android-only mobile; no desktop adapter; iOS absent; no coverage, signing or reproducible-build evidence; documentation/evidence drift.
- **Dependencies for next phase:** Phase 1 produces the authoritative spec and data-driven backend capability matrix that WS-01's parity harness (C2-01-T2) consumes. Phase 1 also produced the doc-consistency test that prevents drift.

---

## 5. PHASE 2 TECHNICAL ASSESSMENT

### 5.1 Overview
Phase 2 objective must close the runtime gaps that limit correctness, security and measurability, building on the accepted Phase 1 work. The Phase 1 deliverables (reconciled spec, data-driven backend capability matrix, executable conformance harness) are the prerequisite foundation. Without Phase 1, every later workstream would invent its own evidence — the architectural assessment (W2/W3) explicitly states this.

The current technical baseline has 22 open risks across 5 severity levels (3 High, 9 Medium, 4 Low/Informational; 1 Unknown). No Critical open risk exists (pre-C1 risks are closed). The highest-value Phase 2 candidates address the most impactful gaps with bounded source scope.

### 5.2 Five High-Value Phase 2 Candidates

#### P2-A: Real Server Integration Verification for PostgreSQL, MySQL, MariaDB
- **Rationale:** Three driver codebases exist (`ndb.rs` references all four drivers) but zero live-server integration tests exist in CI. `cargo audit` is clean but transitive trust is inherent. This candidate turns "IMPLEMENTED BUT NOT VERIFIED" into verified evidence, revealing the real defect list (maintenance-connection ordering bugs, row decoding failures, SQL splitting issues, silent scalar conversion).
- **Technical justification:** The repository's own docs explicitly state SQLite only is verified; PostgreSQL/MySQL/MariaDB are present in code but unverified as production-ready. Three High open risks in SR-C2-11 relate to this.
- **Existing behaviour:** Driver compilation (`mysql = "28.0.3"`, `postgres = "0.19.14"`, `rusqlite = { version = "0.44.0", features = ["bundled"] }`) is not production verification.
- **Required behaviour:** Same automated test suite passes against live PostgreSQL 16, MySQL 8, and MariaDB 11 servers; maintenance-connection ordering fixed; row decoding with type conversion; SQL statement splitting quote-aware.
- **Proposed architecture:** New CI job with `services:` containers; new test file `ndb_server_integration_tests.rs`; driver-neutral `Database::transaction` support; `quote_ident`/allowlist for identifiers; fix `db_create` maintenance-connection ordering bug.
- **Exact source files likely affected:**
  - `C:\xampp\htdocs\nxl\.github\workflows\ci.yml` — add services/gate job (owner approval gate).
  - `C:\xampp\htdocs\nxl\compiler\src\ndb.rs:293-330` — maintenance client, `db_create`/`db_drop` ordering.
  - `C:\xampp\htdocs\nxl\compiler\src\ndb.rs:712-756` — row decoding with type conversion for PG/MySQL.
  - `C:\xampp\htdocs\nxl\compiler\src\ndb.rs:249-262, 1102-1107` — quote-aware SQL splitting.
  - `C:\xampp\htdocs\nxl\compiler\Cargo.toml` — if dev-features for test connections.
  - `C:\xampp\htdocs\nxl\compiler\tests\ndb_server_integration_tests.rs` — new file (new report).
- **External infrastructure required:** GitHub Actions `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` with health checks and test credentials; equivalent local Docker Compose for developer runs.
- **Classification:** CONFIRMED gap (infrastructure + code defects); STRONGLY INFERRED from code inspection and doc statements.

#### P2-B: Pool Hardening + Concurrency Verification
- **Rationale:** Connection pool has check-then-act race (`ndb.rs:977-978`), non-atomic capacity reservation, no health validation on release, global `Mutex<BTreeMap<i64, Database>>` in `std::db` serialises all DB work, no multi-thread contention tests. This directly addresses SR-C2-04 (blocking operations non-cancellable) and SR-C2-05 (thread/context isolation).
- **Technical justification:** Pool capacity race: two threads can exceed `max_size` because `created` load and `fetch_add` are non-atomic. `PooledConnection::drop` returns possibly dirty/aborted connections without health check. `std::db` holds global `Mutex` for entire query/execute, meaning only one DB operation at a time — no concurrent scaling.
- **Existing behaviour:** Pool verified only by single-threaded reuse/bounding test (`ndb_tests.rs:443-478`). `ConnectionPool` only appears in `ndb.rs`, not wired into `std::db` or CLI.
- **Required behaviour:** Atomic capacity reservation; checkout health check/reset; idle eviction; pool wired into `std::db` and CLI; multi-thread contention/exhaustion/failure-return tests; no check-then-act race.
- **Proposed architecture:** Fix `ndb.rs:924-1053` atomic capacity; add `std::db` pool wiring; new concurrency test file; migrate `programme_b_p15_tests.rs` handle lifecycle.
- **Exact source files likely affected:**
  - `C:\xampp\htdocs\nxl\compiler\src\ndb.rs:924-1053` — atomic capacity fix, health check, idle eviction.
  - `C:\xampp\htdocs\nxl\compiler\src\stdlib.rs:2470-2577` — replace global `Mutex<BTreeMap<i64, Database>>` with pool.
  - `C:\xampp\htdocs\nxl\compiler\tests\ndb_tests.rs:443-478` — extend with concurrency.
  - `C:\xampp\htdocs\nxl\compiler\tests\programme_b_p15_tests.rs` — handle lifecycle tests.
- **External infrastructure required:** SQLite (built-in) for baseline; PostgreSQL/MySQL/MariaDB servers from P2-A for real pooled-connection semantics.
- **Classification:** CONFIRMED code defects (race conditions, wiring gaps); STRONGLY INFERRED from source inspection and CR2 report.

#### P2-C: Production Configuration, TLS, Connection Strings and Timeouts
- **Rationale:** `DatabaseConfig` has manual line parser; hardcoded `postgres::NoTls`; no `connect_timeout`/`statement_timeout`/`idle_timeout`/`pool_size`/`tls` fields; no env-var override (`DATABASE_URL`); manual password storage plaintext; `display_target` omits password; `db:fresh --seed` double-seeding; `make_migration` timestamp collisions (second-granular). These gaps block production deployment and relate to SR-C2-07 (no TLS), SR-C2-12 (package trust), SR-C2-13 (unsigned installers).
- **Technical justification:** `DatabaseConfig` `ndb.rs:89-174` fields: `driver, path, host, port, user, password, dbname`; manual parser 116-150; default port 5432 / user `root` (100-112); mysql/mariadb port auto-switch to 3306 (145-148). No TLS config fields. Password stored plaintext in `nxl.toml`. CLI redacts driver errors with heuristic `security::redact` which is keyword-line-based so a URL without a secret keyword is not guaranteed redacted.
- **Existing behaviour:** No production configuration support; no TLS; no URL-encoded credentials; no pool sizing; no connect/statement/idle timeouts.
- **Required behaviour:** Full `DatabaseConfig` with `connect_timeout`, `statement_timeout`, `idle_timeout`, `pool_size`, `tls` config; env-var `DATABASE_URL` override; URL-encoded credentials; fix `db:fresh --seed` double-seeding; `make_migration` timestamp with sub-second precision; migration/advisory lock for concurrent safety.
- **Proposed architecture:** Extended `DatabaseConfig`; env-var parsing; TLS config (support `postgres::NoTls`, `rustls`, `native-tls`); `DATABASE_URL` env-var; fix `db:fresh --seed` and timestamp collisions; migration lock.
- **Exact source files likely affected:**
  - `C:\xampp\htdocs\nxl\compiler\src\ndb.rs:89-174, 293-330, 447-470, 1350-1389, 1455-1462, 1765-1773` — Config extension, fix ordering, timestamp, lock.
  - `C:\xampp\htdocs\nxl\compiler\src\cli.rs:2918-2935` — fix `db:fresh --seed` double-seed.
  - `C:\xampp\htdocs\nxl\compiler\src\docs\24-nxl-toml.md:158-170` — Toml config docs.
  - `C:\xampp\htdocs\nxl\compiler\tests\ndb_tests.rs` — config and seed tests.
  - `C:\xampp\htdocs\nxl\docs\06-ndb.md` — status update.
- **External infrastructure required:** TLS-enabled PostgreSQL and MySQL/MariaDB test servers (self-signed certs acceptable) plus a concurrent-migration test harness.
- **Classification:** CONFIRMED code gaps (hardcoded values, missing fields); STRONGLY INFERRED from source inspection and SR-C2-07/12/13 mapping.

#### P2-D: Query/Identifier Safety and Driver-Neutral Transactions in `std.db`
- **Rationale:** Raw SQL text accepted by `exec`, `query_rows`, `exec_multi` with no identifier validation; `quote_ident` used only for `CREATE/DROP DATABASE`; table/column/select/order-by identifiers interpolated raw; naive SQL splitting breaks on semicolons inside strings/comments; `std::db` has no transaction builtin (only raw SQL); SQLite-only `BEGIN IMMEDIATE` in NXL handlers. These gaps affect every database-backed application and relate to SR-C2-11 (untested engines), SR-C2-21 (backend parity).
- **Technical justification:** `quote_ident` at `ndb.rs:215-221` used only for `CREATE/DROP DATABASE` — does not escape embedded quotes. Table/column/select/order-by identifiers interpolated raw at `ndb.rs:789-831` (`insert`/`update`/`delete`), `1624-1663` (`Query::where_eq`, `order_by`, `to_sql_for`), `1718-1760` (`Query::insert/update/delete`). `std::db` `script` at `stdlib.rs:2566-2570` accepts raw SQL. No transaction builtin — only raw `BEGIN IMMEDIATE`/`COMMIT`/`ROLLBACK` in NXL handlers. `From<postgres::Error>`/`From<mysql::Error>` collapse all errors to `NdbError::Connect`.
- **Existing behaviour:** SQLite injection regression test (`ndb_tests.rs:183-226`) keeps `' OR '1'='1` as data. No identifier-injection test. No driver-neutral transaction API.
- **Required behaviour:** Apply `quote_ident`/allowlist validation to table/column/select/order-by identifiers; quote-aware SQL script splitting; expose driver-neutral `std.db.begin/commit/rollback` (or Rust `Database::transaction`) instead of SQLite-only `BEGIN IMMEDIATE`; harden error redaction for credential-bearing URLs.
- **Proposed architecture:** Identifier allowlist + `quote_ident` expansion; quote-aware script splitting; `std.db` transaction builtin; error redaction hardening.
- **Exact source files likely affected:**
  - `C:\xampp\htdocs\nxl\compiler\src\ndb.rs:215-221, 249-262, 789-831, 836-851, 1055-1146, 1556-1572, 1624-1663, 1718-1760` — quote_ident, identifier validation, query methods.
  - `C:\xampp\htdocs\nxl\compiler\src\stdlib.rs:2464-2577, 3257-3285` — `std::db` API, transaction builtin.
  - `C:\xampp\htdocs\nxl\compiler\src\security.rs:284-338` — error redaction hardening.
  - `C:\xampp\htdocs\nxl\compiler\tests\ndb_tests.rs:183-226` — injection regression (extend).
  - `C:\xampp\htdocs\nxl\compiler\tests\programme_b_p15_tests.rs` — handler transaction tests.
  - `C:\xampp\htdocs\nxl\examples\task-management-api\handlers\{create,update,delete}.nxl` — handler examples.
- **External infrastructure required:** SQLite for unit/regression; PostgreSQL/MySQL/MariaDB servers from P2-A to prove dialect-neutral transaction and identifier behaviour.
- **Classification:** CONFIRMED code gaps (raw SQL acceptance, no identifier safety); STRONGLY INFERRED from source inspection and SR-C2-11/21 mapping.

#### P2-E: Backup and Restore Implementation
- **Rationale:** No `backup`/`restore` functions exist in `ndb.rs` or CLI; manual stop-writers-and-copy procedure for SQLite only (docs `23-ndb-backup-restore.md:1-61`); test simulates `fs::copy`; P4R report marks "No backup CLI command added" and "Partially addressed (SQLite only)". This gap blocks production deployment and relates to SR-C2-11 (network DB unverified).
- **Technical justification:** No `backup`/`restore` functions in `C:\xampp\htdocs\nxl\compiler\src\ndb.rs` (1-1817) or CLI `cli.rs:734-752, 2800-2978`. Manual procedure explicitly SQLite-only with stop writers, copy, no scheduler/retention/encryption. Test simulates `fs::copy` (`phase_4r_ndb_sqlite_tests.rs:25-66`). P4R report: "Partially addressed (SQLite only)".
- **Existing behaviour:** Manual SQLite backup procedure only; no CLI commands; no online backup for PG/MySQL/MariaDB; no checksums, retention, rotation, or restore verification.
- **Required behaviour:** Add `nxlc db:backup` / `db:restore` (SQLite online `.backup()`/`VACUUM INTO`; `pg_dump`/`pg_restore` and `mysqldump`/`mysql` for servers); checksums, retention/rotation; restore verification; replace manual procedure.
- **Proposed architecture:** Backup module in `ndb.rs`; CLI commands in `cli.rs`; main.rs dispatch; docs `23-ndb-backup-restore.md` update; new backup/restore tests.
- **Exact source files likely affected:**
  - `C:\xampp\htdocs\nxl\compiler\src\ndb.rs` — backup/restore module addition.
  - `C:\xampp\htdocs\nxl\compiler\src\cli.rs:734-752, 2800-2978` — `db:backup`, `db:restore` commands.
  - `C:\xampp\htdocs\nxl\compiler\src\main.rs:470-568` — command dispatch.
  - `C:\xampp\htdocs\nxl\docs\23-ndb-backup-restore.md:1-61` — procedure update.
  - `C:\xampp\htdocs\nxl\compiler\tests\phase_4r_ndb_sqlite_tests.rs:25-66` — extend; new tests.
  - New `C:\xampp\htdocs\nxl\compiler\tests\ndb_backup_restore_tests.rs` — new file (new report).
- **External infrastructure required:** Running PG/MySQL/MariaDB servers and their client dump/restore binaries; writable backup volume; SQLite WAL-mode fixtures.
- **Classification:** CONFIRMED gap (no CLI/implementation); STRONGLY INFERRED from P4R report and code absence.

### 5.3 Recommended Order
1. **P2-A first** (real server integration verification) — establishes whether existing driver code works at all and reveals the real defect list. It is the prerequisite for P2-C and P2-D which need live server evidence.
2. **P2-C second** (production configuration, TLS, connection strings, timeouts) — uses P2-A server credentials; addresses three High open risks (SR-C2-07, SR-C2-11, SR-C2-12/13).
3. **P2-B third** (pool hardening + concurrency verification) — addresses SR-C2-04 and SR-C2-05; can run on SQLite baseline with P2-A servers for real pooled-connection semantics.
4. **P2-D fourth** (query/identifier safety and driver-neutral transactions) — addresses SR-C2-11 and SR-C2-21; needs P2-A servers to prove dialect-neutral behaviour.
5. **P2-E fifth** (backup and restore implementation) — addresses SR-C2-11; depends on P2-A (server availability for pg_dump/mysqldump) and P2-C (configuration).

Each candidate should carry an explicit CI/integration gate; otherwise non-SQLite drivers remain IMPLEMENTED BUT NOT VERIFIED.

---

## 6. SELECTED PRIMARY PHASE 2 OBJECTIVE

### 6.1 Recommended Objective: P2-A — Real Server Integration Verification for PostgreSQL, MySQL, MariaDB

**Objective:** Prove that the existing NDDB driver code (PostgreSQL, MySQL, MariaDB) works against live servers by adding gated integration tests that cover the full data lifecycle, fix the documented maintenance-connection ordering bugs, and establish verified driver status. This is the highest-signal Phase 2 candidate because:
- It turns "IMPLEMENTED BUT NOT VERIFIED" into CONFIRMED or IBPV for all four drivers.
- It reveals the real defect list that other Phase 2 candidates (P2-C, P2-D, P2-E) depend on for evidence.
- It is the prerequisite that the workstream dependency graph requires: C2-03-T1 (P2-A) → C2-02-T2 → C2-06-T1/T2 → C2-07-T3; C2-01-T4/T5 depend on owner decisions about TLS and capability defaults that this evidence would inform.
- It has clearly bounded source scope: new CI job, new test file, a focused set of ndb.rs and stdlib.rs fixes.
- It has measurable acceptance criteria: one integration suite green on all four engines; maintenance-connection ordering fixed; row decoding with type conversion; SQL splitting quote-aware.
- It is independently testable in CI with `services:` containers.
- It avoids unnecessary changes to stable subsystems (only ndb.rs, stdlib.rs, Cargo.toml, ci.yml, new test file).
- It provides a demonstrable improvement: NDB goes from "code presence ≠ production readiness" to "verified against live servers."

### 6.2 Alternative Objectives (ranked)
- **P2-C** (Production configuration, TLS, timeouts) — high value but depends on P2-A server evidence.
- **P2-D** (Query/identifier safety and driver-neutral transactions) — high value but depends on P2-A for dialect-neutral proofs.
- **P2-B** (Pool hardening + concurrency) — moderate value; can start on SQLite baseline but needs P2-A servers for real pooled-connection semantics.
- **P2-E** (Backup and restore) — moderate value; depends on P2-A for server-side dump binaries.

### 6.3 Final Recommendation
**Primary Phase 2 objective: P2-A — Real Server Integration Verification for PostgreSQL, MySQL, MariaDB.** Submit for owner approval of CI workflow change (services containers, test credentials) and define the exact test file scope. Once P2-A is accepted and evidence is gathered, the remaining candidates (P2-C through P2-E) can be scoped with real server data.

---

## 7. PHASE 2 IMPLEMENTATION PROPOSAL — SCOPE SUMMARY

### 7.1 Phase Identifier and Title
- **Phase identifier:** C2-P2
- **Phase title:** Runtime Foundation Completion
- **Primary objective:** P2-A — Real Server Integration Verification for PostgreSQL, MySQL, MariaDB

### 7.2 Technical Justification
- Phase 1 (C2-P1) established the authoritative spec and data-driven backend capability matrix, which is the prerequisite for any "implemented" claim.
- The current baseline has 22 open risks; 3 High (SR-C2-01, SR-C2-02, SR-C2-11), 9 Medium, 4 Low/Informational, 1 Unknown.
- The highest-impact gap is the unverified NDDB driver code: driver compilation ≠ production verification. Three High open risks (SR-C2-07/11/12-13) relate to this gap.
- P2-A is the cheapest to start (test-only work with CI services) and produces evidence that enables all other Phase 2 candidates.
- No runtime behaviour changes; test-and-documentation work only (consistent with Phase 1 policy).

### 7.3 Existing Behaviour
- NDDB driver code exists for all four engines (SQLite verified locally; PostgreSQL/MySQL/MariaDB driver crates compiled in `Cargo.toml`; `Driver::from_name` tested in `ndb_tests.rs:272-293`).
- CI `c.yml` has no `services:` block, no container definitions, no `DATABASE_URL`/`PG*`/`MYSQL_*` env vars, no DB service startup, no server health checks.
- Repo docs explicitly state SQLite only is verified; PostgreSQL/MySQL/MariaDB are present in code but unverified as supported/production-ready.

### 7.4 Required Behaviour
- Same automated test suite passes against live PostgreSQL 16, MySQL 8, and MariaDB 11 servers.
- Maintenance-connection ordering fixed in `db_create`/`db_drop` (bug: `open_config` fails before `maintenance_client` is reachable).
- Row decoding with type conversion for non-text columns (PG: `r.try_get::<_, Option<String>>(i)?` for every column; MySQL: similar).
- SQL statement splitting quote-aware (current naive `;` split breaks on semicolons in string literals/comments).
- `db:fresh --seed` no longer double-seeds.
- `make_migration` timestamp with sub-second precision; migration/advisory lock for concurrent safety.

### 7.5 Proposed Architecture
- New GitHub Actions CI job with `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` and health checks.
- New test file `compiler/tests/ndb_server_integration_tests.rs` covering full data lifecycle.
- Focused fixes in `compiler/src/ndb.rs` (maintenance client, row decoding, SQL splitting, quote_ident expansion).
- `Cargo.toml` dev-feature gate for test connections (optional, behind owner approval).
- Documentation updates: `docs/06-ndb.md:5` status change; `docs/24-nxl-toml.md:158-170` extended.

### 7.6 Exact Source Files or Modules Likely Affected
Confirmed affected (must change):
1. `C:\xampp\htdocs\nxl\.github\workflows\ci.yml` — add services/gate job (owner approval gate).
2. `C:\xampp\htdocs\nxl\compiler\src\ndb.rs` — maintenance-connection ordering fix; row decoding type conversion; quote-aware SQL splitting; `quote_ident` expansion; `DatabaseConfig` extension with TLS/timeout fields.
3. `C:\xampp\htdocs\nxl\compiler\Cargo.toml` — optional dev-feature gate for test connections (behind owner approval).
4. `C:\xampp\htdocs\nxl\compiler\tests\ndb_server_integration_tests.rs` — new file (new report; must not overwrite existing).
5. `C:\xampp\htdocs\nxl\docs\06-ndb.md:5` — status update based on evidence.
6. `C:\xampp\htdocs\nxl\docs\24-nxl-toml.md:158-170` — extended config documentation.

Potentially affected (investigate, may not change):
- `C:\xampp\htdocs\nxl\compiler\src\stdlib.rs:2464-2577` — `std::db` API if pool wiring needed.
- `C:\xampp\htdocs\nxl\compiler\src\cli.rs:2918-2935` — `db:fresh --seed` fix (may be separate PR).
- `C:\xampp\htdocs\nxl\docs\06-ndb.md` — full status rewrite.
- `C:\xampp\htdocs\nxl\dist\PRODUCTION_READINESS.md:21` — if tier claims update needed.

### 7.7 Proposed Test Files and Test Scenarios
New test file (must not overwrite existing): `compiler/tests/ndb_server_integration_tests.rs`
- `Database::open` / `db_create` / `db_drop` against each server (fix maintenance-connection ordering).
- `exec` / `query_rows` / `insert` / `update` / `delete` over each driver (parameterised queries, injection resistance).
- `migrate` / `rollback` / `refresh` / `fresh` / `run_seeders` / `run_factory` against each driver (transaction safety, batch correctness).
- `DatabaseTransactions` usage across drivers (SQLite/Postgres/MySQL/MariaDB).
- `std.db` script execution over each driver.
- Row decoding verification (text int float bool conversion for PG; MySQL scalar conversion).
- SQL statement splitting quote-aware test (semicolons in strings/comments).
- `db:fresh --seed` no-double-seed test.
- Connection pool exhaustion and clean-error return test.

### 7.8 Dependencies
- Owner approval for CI workflow change (services containers, test credentials).
- Owner decision on TLS dependency (C2-01-T3) — P2-A will reveal whether TLS is a blocker.
- Phase 1 completion confirmed (all seven acceptance criteria PASS, CI green on `9c7f101`).
- No source code modifications permitted until owner approval of Phase 2 scope.

### 7.9 Security Implications
- Test credentials stored in GitHub Actions secrets (not in source); no production credentials exposed.
- Integration tests use separate test databases; no data loss risk to production.
- Fixing `db_create`/`db_drop` maintenance-connection ordering reduces risk of accidental target-database destruction.
- Quote-aware SQL splitting prevents injection through migration/seeders/factories with semicolons in strings.
- Error redaction hardening for credential-bearing URLs (SR-C2-12/13).
- No new dependencies added beyond CI `services:` containers (already audited clean by `cargo audit`).

### 7.10 Backward-Compatibility Implications
- All fixes are additive; no existing behaviour changed.
- `DatabaseConfig` extension is opt-in (new fields; existing config parses with defaults).
- `make_migration` timestamp change from second-granular to sub-second may affect user migration files; documented migration policy needed.
- `db:fresh --seed` fix may change behaviour for users relying on the double-seed pattern; documented as corrected behaviour.
- All changes behind CI gate; local builds unaffected unless developer opt-in to test connections.

### 7.11 Risks
| Risk | Mitigation |
|---|---|
| CI job hangs on slow server startup | Health check with 60s timeout; fail fast if unresponsive; document expected startup times. |
| Test credentials leaked in logs | Use GitHub Actions secrets only; no credentials in source; `cargo audit` clean. |
| Existing user migration files break from timestamp change | Document migration policy; provide migration script; opt-in via feature flag. |
| `db:fresh --seed` behaviour change surprises users | Document as corrected behaviour; provide upgrade path; deprecation period. |
| TLS dependency addition (owner approval still needed) | P2-A evidence informs C2-01-T3 decision; do not add TLS without explicit owner approval. |
| Server containers not available in all CI runners | Fallback: mark task BLOCKED until owner provides Docker/container infrastructure. |

### 7.12 Complexity Estimate
- **Engineering effort:** L (3-5 engineer-days for fixes; ~1 day for CI job; ~1 day for test file; ~1 day for docs).
- **CI/runtime effort:** M (services containers add ~2-5 min per job; three-platform matrix).
- **Risk:** Medium (TLS dependency, server container availability, existing migration breakage); mitigated by owner approval gates and documented opt-ins.

### 7.13 Required External Infrastructure
- GitHub Actions `services:` containers: `postgres:16`, `mysql:8`, `mariadb:11` with health checks and test credentials.
- Equivalent local Docker Compose for developer runs (optional; behind feature flag).
- No external infrastructure required for the assessment/reporting phase.

### 7.14 Implementation Sequence
1. Owner approves Phase 2 scope (P2-A first, then P2-C/P2-D/P2-E in sequence).
2. Add GitHub Actions CI job with `services:` containers (ci.yml change; owner approval gate).
3. Create new test file `compiler/tests/ndb_server_integration_tests.rs`.
4. Fix `compiler/src/ndb.rs`: maintenance-connection ordering; row decoding type conversion; quote-aware SQL splitting; `quote_ident` expansion; `DatabaseConfig` extension with TLS/timeout fields.
5. Update `Cargo.toml` with optional dev-feature gate for test connections.
6. Update documentation: `docs/06-ndb.md:5`, `docs/24-nxl-toml.md:158-170`, `docs/23-ndb-backup-restore.md` (if P2-E follows).
7. Run local workspace validation: `cargo test --workspace --no-fail-fast` green (54 targets, baseline 1376 passed).
8. Push commit; monitor three-platform CI (Ubuntu, Windows, macOS).
9. Record acceptance criteria evidence; submit for owner acceptance.

### 7.15 Regression Strategy
- Full workspace test: `cargo test --workspace --no-fail-fast` must remain at 0 failed, 1376 passed (baseline).
- Conformance harness: `cargo test --test conformance_tests` 11/11 passed.
- Clippy: `cargo clippy --all-targets -- -D warnings` exit 0.
- Formatting: `cargo fmt --all -- --check` exit 0.
- Audit: `cargo audit --no-fetch` exit 0.
- If any regression, revert the specific change and document; no mass revert.

### 7.16 Cross-Platform CI Requirements
- GitHub Actions run on Ubuntu, Windows and macOS with `services:` containers.
- Three-leg test: `test (ubuntu-latest)`, `test (windows-latest)`, `test (macos-latest)` all must pass.
- `build`, `fmt`, `clippy`, `dependency-audit` all must pass.
- If any platform is unavailable, mark BLOCKED and record owner decision.

### 7.17 Acceptance Criteria
1. **Functional correctness:** Integration suite green on PostgreSQL 16, MySQL 8, MariaDB 11 in CI (all seven jobs pass).
2. **Regression protection:** Full workspace green (54 targets, 1376 passed, 0 failed); conformance harness 11/11; clippy -D warnings 0; fmt 0; audit 0.
3. **Formatting:** `cargo fmt --all -- --check` exit 0.
4. **Clippy:** `cargo clippy --all-targets -- -D warnings` exit 0.
5. **Dependency audit:** `cargo audit --no-fetch` exit 0.
6. **Release build:** `cargo build --release` exit 0.
7. **Full workspace tests:** `cargo test --workspace --no-fail-fast` 0 failed, 1376 passed, 0 ignored.
8. **Relevant cross-platform tests:** Ubuntu, Windows and macOS test legs all pass `cargo test --workspace --no-fail-fast`.
9. **Security validation:** No new high risks introduced; SR-C2-07 (TLS) decision documented; error redaction hardening; test credentials in secrets only.
10. **Documentation:** `docs/06-ndb.md:5` updated; `docs/24-nxl-toml.md:158-170` extended; `docs/23-ndb-backup-restore.md` (if P2-E follows).
11. **CI evidence:** GitHub Actions run ID and conclusion recorded; per-job step conclusions visible.
12. **No production source change:** Only `ci.yml`, `Cargo.toml` (dev-feature gate), `ndb.rs`, new test file, docs modified.

### 7.18 Exit Conditions
- **Success:** Integration suite green on all four engines in CI; full workspace green; all mechanical gates exit 0; owner accepts Phase 2 completion report.
- **Failure:** Any integration test fails on a server; full workspace regression; mechanical gate failure; owner rejects scope and requests remediation.
- **Stop condition:** No source code modified until owner approval; all eight preserved initiation reports untouched; WS-01 not implemented; LC-024 not fixed; no later C2 phase started.

---

## 8. ACCEPTANCE CRITERIA (Proposed for Phase 2)

### 8.1 Functional Correctness
- **Criterion:** Integration suite green on PostgreSQL 16, MySQL 8, MariaDB 11 in CI.
- **Evidence:** GitHub Actions run with all seven jobs SUCCESS; `test (ubuntu-latest)`, `test (windows-latest)`, `test (macos-latest)` all pass `cargo test --workspace --no-fail-fast` with ndb_server_integration_tests green.
- **Threshold:** 3/3 platform legs pass; no job conclusion `failure` or `cancelled`.

### 8.2 Regression Protection
- **Criterion:** Full workspace green (54 targets, 1376 passed, 0 failed); conformance harness 11/11; clippy -D warnings 0; fmt 0; audit 0.
- **Evidence:** `cargo test --workspace --no-fail-fast` output; `cargo test --test conformance_tests` output; `cargo clippy --all-targets -- -D warnings` exit code; `cargo fmt --all -- --check` exit code; `cargo audit --no-fetch` exit code.
- **Threshold:** Zero failures; no test weakened or removed from existing suite.

### 8.3 Formatting
- **Criterion:** `cargo fmt --all -- --check` exit 0.
- **Evidence:** Exact exit code 0; no file changes outside `specifications/` and `docs/` (which have pre-existing CRLF notes).

### 8.4 Clippy
- **Criterion:** `cargo clippy --all-targets -- -D warnings` exit 0.
- **Evidence:** Exact exit code 0; no new warnings in any target.

### 8.5 Dependency Audit
- **Criterion:** `cargo audit --no-fetch` exit 0, no new advisories.
- **Evidence:** Exact exit code 0; audit report same or fewer advisories than baseline (1673, 230 crates).

### 8.6 Release Build
- **Criterion:** `cargo build --release` exit 0.
- **Evidence:** Exact exit code 0; release artifacts unchanged.

### 8.7 Full Workspace Tests
- **Criterion:** `cargo test --workspace --no-fail-fast` 0 failed, 1376 passed, 0 ignored (baseline).
- **Evidence:** Exact test count and outcome distribution.

### 8.8 Relevant Cross-Platform Tests
- **Criterion:** Ubuntu, Windows and macOS test legs all pass `cargo test --workspace --no-fail-fast`.
- **Evidence:** Three-platform CI run (7/7 jobs SUCCESS) with per-leg test output.

### 8.9 Security Validation
- **Criterion:** No new high risks introduced; SR-C2-07 (TLS) decision documented; error redaction hardening; test credentials in secrets only.
- **Evidence:** Security risk register unchanged or updated with documented decisions; no new SR-C2 IDs elevated; test credentials verified in GitHub Actions secrets.

### 8.10 Documentation
- **Criterion:** `docs/06-ndb.md:5` updated; `docs/24-nxl-toml.md:158-170` extended; new test file documented.
- **Evidence:** File modifications with exact change summaries; cross-consistency with `specifications/language-conformance.md` and `specifications/backend-capability-matrix.md`.

### 8.11 CI Evidence
- **Criterion:** GitHub Actions run ID and conclusion recorded; per-job step conclusions visible; three-platform matrix green.
- **Evidence:** Run URL, job names, conclusions, attempt number, head SHA.

### 8.12 No Production Source Change
- **Criterion:** Only `ci.yml`, `Cargo.toml` (dev-feature gate, behind feature flag), `ndb.rs`, new test file, and docs modified; no production source, dependency, lockfile, CI workflow (production jobs), or release file changed.
- **Evidence:** `git diff --name-only` restricted to allowed paths; `git status --porcelain` shows only allowed changes.

---

## 9. DEFERRED ITEMS

The following items are identified for potential Phase 3 or later, not authorised in Phase 2:
- P2-B: Pool hardening + concurrency verification (depends on P2-A evidence; can start on SQLite baseline).
- P2-C: Production configuration, TLS, connection strings and timeouts (depends on P2-A; C2-01-T3 owner decision required).
- P2-D: Query/identifier safety and driver-neutral transactions in `std.db` (depends on P2-A server evidence).
- P2-E: Backup and restore implementation (depends on P2-A server availability for pg_dump/mysqldump).
- WS-01 implementation (C2-01-T1..T8) — separate phase, owner decisions on SSRF/fs and capability defaults, TLS dependency, CI workflow changes.
- LC-024 remediation — separate workstream (WS-01), not authorised in Phase 1 or Phase 2 assessment.
- Android on-device verification, iOS feasibility, desktop adapter toolkit decision — C2-06-T4/T6, owner decision required.
- Clean-machine install per OS, registry protocol design, package signing/trust model — C2-05, owner decisions required.
- Coverage measurement, release signing, gate automation — C2-07, owner approval required.
- Each later C2 phase itself — separate owner approval.

---

## 10. EXPLICIT PROHIBITIONS (Reiterated for This Report)

Do not:
- Start another Programme C2 phase.
- Implement WS-01.
- Fix LC-024.
- Modify the eight preserved initiation reports.
- Commit or push additional files (assessment and planning only; six reports to be written locally, uncommitted).
- Modify dependencies or CI workflows (only the six required reports; any CI changes require separate owner approval).
- Modify source code or tests (assessment and planning only; implementation unauthorised).
- Overwrite the six proposed report filenames (conflict check: all six files currently non-existent).

---

## 11. MANDATORY STOP CONDITION

After completing the six reports:
- **STOP.**
- Do not implement Phase 2.
- Do not start WS-01 or fix LC-024.
- Do not commit, push or publish any files.
- Submit the proposal for owner review.
- Wait for explicit written approval of the Phase 2 scope and implementation prompt.

---