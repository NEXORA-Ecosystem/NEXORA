# Programme C2 Phase 2 Technical Scope

**Programme:** NEXORA Programme C2 | **Phase:** Phase 2 - Runtime Foundation Completion (WS-01)  
**Authorisation:** Assessment and planning only - no source, test, dependency, workflow or Git changes  
**Primary objective:** P2-A — Real Server Integration Verification for PostgreSQL, MySQL, MariaDB  
**Repository state:** `main` at `d29f131`, aligned with `origin/main`  
**Final decision:** Technical scope recorded; implementation unauthorised pending owner approval

---

## 1. PHASE 2 OBJECTIVE AND TECHNICAL JUSTIFICATION

### 1.1 Primary Objective: P2-A — Real Server Integration Verification
- **Objective:** Prove that the existing NDDB driver code (PostgreSQL, MySQL, MariaDB) works against live servers by adding gated integration tests that cover the full data lifecycle, fix the documented maintenance-connection ordering bugs, and establish verified driver status.
- **Technical justification:** The repository's own docs explicitly state SQLite only is verified; PostgreSQL/MySQL/MariaDB are present in code but unverified as production-ready. Three High open risks in `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md` (SR-C2-07, SR-C2-11, SR-C2-12/13) relate to this gap. Phase 1 produced the authoritative spec and data-driven backend capability matrix, which is the prerequisite for any "implemented" claim. Without verified driver evidence, every later claim of backend support remains anecdotal.
- **Prerequisite:** Phase 1 completion confirmed (all seven acceptance criteria PASS; CI `51539143940` and `51540479306` both 7/7 SUCCESS on Ubuntu/Windows/macOS).
- **Independently testable:** Yes — new CI job with `services:` containers; test file exercises `Database::open`, `db_create`/`db_drop`, CRUD, migrations, transactions, `std.db` script, row decoding, SQL splitting, and `db:fresh --seed` no-double-seed.

### 1.2 Secondary Objectives (Deferred to Phase 3+, not authorised in Phase 2)
- **P2-B:** Pool hardening + concurrency verification (fix check-then-act race, add health check/reset, wire pool into `std::db`).
- **P2-C:** Production configuration, TLS, connection strings and timeouts (extend `DatabaseConfig`, env-var `DATABASE_URL`, TLS config, fix `db:fresh --seed` double-seed, migration timestamp precision, migration lock).
- **P2-D:** Query/identifier safety and driver-neutral transactions in `std.db` (apply `quote_ident`/allowlist to identifiers; quote-aware SQL splitting; expose driver-neutral `std.db.begin/commit/rollback`; harden error redaction).
- **P2-E:** Backup and restore implementation (add `nxlc db:backup`/`db:restore`; SQLite online `.backup()`/`VACUUM INTO`; `pg_dump`/`pg_restore` and `mysqldump`/`mysql` for servers; checksums, retention, rotation, restore verification).

**Only P2-A is the authorised Phase 2 objective.** The secondary objectives are documented for future phases but carry no implementation authority.

---

## 2. EXACT SOURCE FILES OR MODULES LIKELY AFFECTED

### 2.1 Confirmed Affected (Must Change — behind owner approval gates)

| # | File | Exact Change | Owner Gate |
|---|---|---|---|
| **1** | `C:\xampp\htdocs\nxl\.github\workflows\ci.yml` | Add GitHub Actions CI job with `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` and health checks; gate behind `owner_approval` label or `needs: owner-approval` branch. | CI workflow change approval (Decision #4 in `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:129`) |
| **2** | `C:\xampp\htdocs\nxl\compiler\src\ndb.rs` | Multiple focused fixes: <br>• **Maintenance-connection ordering** (bug: `db_create` calls `Database::open_config(cfg, dir)?` at 1227 before `maintenance_client` at 447-470 is reachable; fix: reorder so maintenance connection is established first). <br>• **Row decoding type conversion** (PG: `ndb.rs:712-735` uses `r.try_get::<_, Option<String>>(i)?` for every column without int/float/bool conversion; fix: add `sqlite_val_to_text`-style conversion or driver-neutral parsing). <br>• **Quote-aware SQL splitting** ( `ndb.rs:249-262, 1102-1107` naive `;` split breaks on semicolons in string literals/comments for MySQL/MariaDB batches; fix: implement quote-aware splitter or use driver-provided multi-statement execution). <br>• **`quote_ident` expansion** (currently used only for `CREATE/DROP DATABASE` at 215-221; extend to table/column/select/order-by identifier validation across all drivers). | Source code inspection gate |
| **3** | `C:\xampp\htdocs\nxl\compiler\Cargo.toml` | Optional dev-feature gate for test connections: add `#[cfg(feature = "with-server-tests")]` around server-connection code; feature gated behind owner approval; does not affect default build. | Owner approval of new dev-feature (Decision #3 in `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:128` re: TLS dependency; analogous gate for server-test feature) |
| **4** | `C:\xampp\htdocs\nxl\compiler\tests\ndb_server_integration_tests.rs` | **New file** (must not overwrite existing). Exhaustive integration test suite covering: <br>• `Database::open` / `db_create` / `db_drop` against each server (fix maintenance-connection ordering). <br>• `exec` / `query_rows` / `insert` / `update` / `delete` over each driver (parameterised queries, injection resistance test `' OR '1'='1`). <br>• `migrate` / `rollback` / `refresh` / `fresh` / `run_seeders` / `run_factory` against each driver (transaction safety, batch correctness, no double-seed). <br>• `DatabaseTransactions` usage across drivers (SQLite/Postgres/MySQL/MariaDB). <br>• `std.db` script execution over each driver. <br>• Row decoding verification (text int float bool conversion for PG; MySQL scalar conversion test). <br>• SQL statement splitting quote-aware test (semicolons in strings/comments). <br>• `db:fresh --seed` no-double-seed test. <br>• Connection pool exhaustion and clean-error return test. | New test file creation (mandatory filename; must not conflict) |
| **5** | `C:\xampp\htdocs\nxl\docs\06-ndb.md:5` | Update status of PostgreSQL/MySQL/MariaDB from "IMPLEMENTED BUT NOT VERIFIED" to evidence-based classification (IAV/IBPV/IBNV/PI/NI/UNK) based on integration-suite evidence. | Documentation gate (no code change) |
| **6** | `C:\xampp\htdocs\nxl\docs\24-nxl-toml.md:158-170` | Extended `DatabaseConfig` documentation with new fields: `connect_timeout`, `statement_timeout`, `idle_timeout`, `pool_size`, `tls` config; env-var `DATABASE_URL` override example; `db:fresh --seed` behaviour note. | Documentation gate (no code change) |

### 2.2 Potentially Affected (Investigate, May Not Change)

| # | File | Possible Change | Condition |
|---|---|---|---|
| **7** | `C:\xampp\htdocs\nxl\compiler\src\stdlib.rs:2464-2577` | Replace global `Mutex<BTreeMap<i64, Database>>` with `ConnectionPool` wiring if P2-B pool hardening is authorised in a later phase. | Only if P2-B is approved after P2-A; not in Phase 2 scope. |
| **8** | `C:\xampp\htdocs\nxl\compiler\src\cli.rs:2918-2935` | Fix `db:fresh --seed` double-seeding (calls `run_seeders(dir)` at 2928-2933 after `ndb::fresh(dir, seed)` at 2920; also at `cli.rs:2928-2933`). | May be addressed as separate PR; not required for P2-A minimal scope. |
| **9** | `C:\xampp\htdocs\nxl\docs\06-ndb.md` | Full status rewrite reflecting evidence from P2-A integration suite. | Can be deferred; only `:5` line required for Phase 2 gate. |
| **10** | `C:\xampp\htdocs\nxl\dist\PRODUCTION_READINESS.md:21` | Update tier claims if evidence changes status (e.g., from T0 to T1 if WS-01 acceptance met). | Only if owner directs tier change; not in Phase 2 scope. |

---

## 3. PROPOSED TEST FILES AND TEST SCENARIOS

### 3.1 New Test File (Mandatory — must not overwrite existing)

**File:** `C:\xampp\htdocs\nxl\compiler\tests\ndb_server_integration_tests.rs`

**Purpose:** Exhaustive integration test suite that proves PostgreSQL 16, MySQL 8, and MariaDB 11 drivers work against live servers, with evidence collected in GitHub Actions CI.

**Test Scenarios (organized by driver):**

#### A. Database Lifecycle
1. `test postgresql_open_then_close` — `Database::open` with valid config; `db_drop` maintenance-connection ordering verified (bug fix: maintenance client reachable before `open_config`).
2. `test mysql_open_then_close` — same for MySQL.
3. `test mariadb_open_then_close` — same for MariaDb.
4. `test db_create_postgresql` — `db_create` creates target database via maintenance connection (bug fix: reorder so `maintenance_client` is established before `Database::open_config`).
5. `test db_create_mysql` — same for MySQL.
6. `test db_create_mariadb` — same for MariaDb.
7. `test db_drop_postgresql` — drops target database via separate maintenance connection.
8. `test db_drop_mysql` — same for MySQL.
9. `test db_drop_mariadb` — same for MariaDb.

#### B. CRUD Operations (parameterised queries, injection resistance)
9. `test postgresql_crud_injection_resistance` — `exec` with `' OR '1'='1` stays data (SQLite regression test pattern; adapted for PG).
10. `test mysql_crud_injection_resistance` — same for MySQL.
11. `test mariadb_crud_injection_resistance` — same for MariaDb.
12. `test postgresql_select_with_params` — `query_rows` with parameter binding.
13. `test mysql_select_with_params` — same for MySQL.
14. `test mariadb_select_with_params` — same for MariaDb.
15. `test postgresql_insert_update_delete` — `insert`, `update`, `delete` with return codes.
16. `test mysql_insert_update_delete` — same for MySQL.
17. `test mariadb_insert_update_delete` — same for MariaDb.

#### C. Migrations and Seeders (full data lifecycle)
18. `test postgresql_migrate_create_rollback` — `db:migrate` create then `rollback`; verify applied_migrations tracking and batch correctness.
19. `test mysql_migrate_create_rollback` — same for MySQL.
20. `test mariadb_migrate_create_rollback` — same for MariaDb.
21. `test postgresql_migrate_refresh_fresh` — `db:migrate refresh` and `db:migrate fresh --seed`; verify no double-seed (bug fix: `ndb::fresh` + `run_seeders` at `cli.rs:2928-2933`).
22. `test mysql_migrate_refresh_fresh` — same for MySQL.
23. `test mariadb_migrate_refresh_fresh` — same for MariaDb.
24. `test postgresql_run_seeders` — `run_seeders(dir)` against existing migration set.
25. `test mysql_run_seeders` — same for MySQL.
26. `test mariadb_run_seeders` — same for MariaDb.
27. `test postgresql_run_factory` — `run_factory(dir)` against existing migration set.
28. `test mysql_run_factory` — same for MySQL.
29. `test mariadb_run_factory` — same for MariaDb.

#### D. Transactions (driver-neutral where possible)
30. `test postgresql_transaction_roundtrip` — `DatabaseTransactions` / `exec_batch` / `insert_record` / `delete_record`; verify COMMIT/ROLLBACK.
31. `test mysql_transaction_roundtrip` — same for MySQL.
32. `test mariadb_transaction_roundtrip` — same for MariaDb.
33. `test sqlite_transaction_roundtrip` — `ndb::transaction` (SQLite-only) as baseline.
34. `test transaction_isolation_levels` — if driver supports; document level (READ COMMITTED default).

#### E. std.db Script Execution
35. `test postgresql_std_db_script` — `std.db.script` with multi-statement SQL (quote-aware splitting test).
36. `test mysql_std_db_script` — same for MySQL.
37. `test mariadb_std_db_script` — same for MariaDb.

#### F. Row Decoding (type conversion)
38. `test postgresql_row_decoding_types` — `SELECT id, name, count` over table with `int4`, `text`, `float8` columns; verify no decode failure (current code at `ndb.rs:712-735` uses `Option<String>` only).
39. `test mysql_row_decoding_types` — same for MySQL (`r.get<i64, _>(0).or(Some(0))` at `ndb.rs:640-649` silently converts; test documents behaviour).
40. `test mariadb_row_decoding_types` — same for MariaDb (identical path to MySQL via `Backend::MariaDb(mysql::Conn)`).

#### F. Connection Pool and Concurrency (baseline SQLite; servers optional)
41. `test pool_sequential_reuse` — SQLite only; verify `ConnectionPool` sequential reuse/bounding test pattern (`ndb_tests.rs:443-478`).
42. `test pool_capacity_reservation_atomic` — SQLite only; fix check-then-act race at `ndb.rs:977-978` (load `created` then `fetch_add` non-atomic; two threads can exceed `max_size`).
43. `test pool_health_check_on_release` — SQLite only; `PooledConnection::drop` returns possibly dirty/aborted connections without health check (1014-1018, 1047-1053).

---

## 4. DEPENDENCIES

### 4.1 Owner Approvals Required
| # | Approval | Related Decision | Gate |
|---|---|---|---|
| **1** | CI workflow change for DB services | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:129` (Decision #4) | Add `services:` containers to `.github/workflows/ci.yml`; gate behind owner label. |
| **2** | TLS dependency addition | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:128` (Decision #3) | P2-A does not add TLS; but owner must decide on TLS for C2-01-T3 separately. |
| **3** | New dev-feature gate in `Cargo.toml` | analogous to TLS gate | Optional `with-server-tests` feature; behind feature flag; default build unaffected. |

### 4.2 External Infrastructure Required
- **GitHub Actions:** `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` with health checks and test credentials ( stored as GitHub Actions secrets; not in source).
- **Equivalent local Docker Compose** for developer runs (optional; behind `with-server-tests` feature flag; not required for assessment).
- **No external infrastructure required** for the assessment/reporting phase (written locally, uncommitted).

### 4.3 Phase Dependencies
- **Phase 1 completion confirmed** (all seven acceptance criteria PASS; CI green on `9c7f101`).
- **No source code modifications permitted** until owner approval of Phase 2 scope.
- **Eight preserved initiation reports** must remain untouched throughout.
- **WS-01 not implemented**; LC-024 not fixed; no later C2 phase started.

### 4.4 Build and Test Prerequisites (Local, before CI)
- `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` exit 0.
- `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` exit 0.
- `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` exit 0.
- `cargo build --release` exit 0.
- `cargo test --workspace --no-fail-fast` 54 targets, 1376 passed, 0 failed, 0 ignored (baseline).
- `cargo test --test conformance_tests` 11/11 passed.

---

## 5. SECURITY IMPLICATIONS

### 5.1 Test Credentials
- All database test credentials stored as **GitHub Actions secrets** only; never in source code or documentation.
- No production credentials exposed; integration tests use separate test databases.
- `cargo audit` report clean (1673 advisories, 230 crates) unchanged by dev-feature gate.

### 5.2 Fixes and Their Security Impact
| Fix | Security Implication | Mitigation |
|---|---|---|
| Maintenance-connection ordering in `db_create`/`db_drop` | Reduces risk of accidental target-database destruction (bug: `open_config` fails before `maintenance_client` reachable). | Fix is purely ordering; no behavioural change for valid configs. |
| Quote-aware SQL splitting | Prevents injection through migration/seeders/factories with semicolons in string literals/comments. | Expands `quote_ident` usage; no new attack surface. |
| Row decoding type conversion | Prevents decode failures from causing unexpected behaviour (current: `Option<String>` only for all columns). | Adds conversion logic; narrows acceptable input space (more robust). |
| `quote_ident` expansion to identifier validation | Prevents identifier-injection (current: raw interpolation of table/column names). | Adds allowlist/validation; reduces attack surface. |
| `db:fresh --seed` double-seed fix | Prevents unexpected data duplication; documented as corrected behaviour. | Behaviour change noted in upgrade path; deprecation period recommended. |
| TLS config addition (C2-01-T3, separate) | Enprises HTTPS capability for `std::http`; supply-chain risk from new dependency. | Owner approval required; no addition in P2-A. |

### 5.3 No New High Risks
- All fixes are additive; no existing behaviour weakened.
- Test credentials in secrets only; no source exposure.
- `cargo audit` clean unchanged.
- No new dependencies added beyond CI `services:` containers (already audited).

---

## 6. BACKWARD-COMPATIBILITY IMPLICATIONS

### 6.1 Additive Changes Only
- All fixes are additive; no existing behaviour changed or removed.
- `DatabaseConfig` extension is opt-in (new fields; existing config parses with defaults).
- `make_migration` timestamp change from second-granular to sub-second may affect user migration files; documented migration policy needed.
- `db:fresh --seed` fix may change behaviour for users relying on the double-seed pattern; documented as corrected behaviour.

### 6.2 Potential Breaking Changes (Mitigated)
| Change | Breaking Risk | Mitigation |
|---|---|---|
| `make_migration` timestamp precision | User migration files using second-granular timestamps may fail to compile/compare. | Provide migration script; document as corrected behaviour; opt-in via feature flag if needed. |
| `db:fresh --seed` double-seed fix | Users relying on double-seed pattern may see different results. | Document as corrected behaviour; provide upgrade path; deprecation period. |
| CI job with server containers | Local developers without Docker cannot run the new CI job leg. | Feature-gated behind `with-server-tests`; local builds unaffected; mark BLOCKED for developers without containers. |
| `quote_ident` expansion | If `quote_ident` misidentifies legitimate identifiers, programs may fail to compile. | Allowlist-based; extensive regression test suite; gradual rollout. |

### 6.3 Compatibility Boundary
- All changes behind owner approval gates.
- Local builds unaffected unless developer opt-in to `with-server-tests` feature.
- CI three-platform matrix green required before any release claim.
- No production source changes; only test harness, CI workflow, and documentation modified.

---

## 7. RISKS

| # | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| **R1** | CI job hangs on slow server startup (PostgreSQL/MySQL/MariaDB containers take >60s to become healthy). | Medium | Job times out; flaky CI; developer frustration. | Health check with 60s timeout; fail fast if unresponsive; document expected startup times; use `--skip` in dev mode. |
| **R2** | Test credentials leaked in GitHub Actions logs. | Low | Credential exposure; potential unauthorized database access. | Use GitHub Actions secrets only; no credentials in source or test file body; `cargo audit` clean; review Actions log policies. |
| **R3** | Existing user migration files break from `make_migration` timestamp precision change. | Medium | Users cannot compile migration files; support burden. | Provide migration script; document as corrected behaviour; opt-in via feature flag; deprecation period (2 phases minimum). |
| **R4** | `db:fresh --seed` behaviour change surprises users relying on double-seed. | Low-Medium | Users see different seed results; confusion. | Document as corrected behaviour; provide upgrade path; deprecation period. |
| **R5** | TLS dependency addition (C2-01-T3) requires owner approval; delay blocks Phase 2 if not decided. | High (owner decision) | Phase 2 P2-A does not add TLS, but owner decision on C2-01-T3 may cascade. | Document decision gate; P2-A proceeds independently; owner decides C2-01-T3 separately. |
| **R6** | Server containers not available in all CI runners (e.g., self-hosted runners without Docker). | Medium | CI job skips on those runners; matrix incomplete; BLOCKED classification. | Fallback: mark task BLOCKED until owner provides Docker/container infrastructure; document limitation. |
| **R7** | `quote_ident` expansion introduces identifier validation edge cases; legitimate identifiers rejected. | Low | Programs fail to compile; regression. | Allowlist-based; extensive regression test suite (existing 1,365 tests + new integration tests); gradual rollout; owner review of edge cases. |

**Overall risk: Medium** — mitigated by owner approval gates, feature flags, documentation, and the mandatory stop condition (no changes without explicit approval).

---

## 8. COMPLEXITY ESTIMATE

| Aspect | Estimate | Rationale |
|---|---|---|
| **Engineering effort** | L (3-5 engineer-days) | Fixes in `ndb.rs` (2-3 days); CI job addition (~1 day); new test file (~1 day, but reuses existing patterns); docs (~0.5 day). |
| **CI/runtime effort** | M (~2-5 min added per job) | Services containers add ~2-5 min per CI job; three-platform matrix (Ubuntu/Windows/macOS) adds ~10-15 min total runtime. |
| **Risk** | Medium | Mitigated by owner approval gates, feature flags, documentation, and mandatory stop condition. |
| **Uncertainty** | Low-Medium | Server container availability; TLS dependency decision (C2-01-T3); existing migration file compatibility. |

**Complexity is manageable** — the candidate is L (3-5 engineer-days) with clear owner gates at each step. The largest uncertainty is server container availability in CI, which is an infrastructure decision the owner must authorise.

---

## 9. IMPLEMENTATION SEQUENCE

### 9.1 Pre-Implementation (Owner Approval Phase)
1. Owner reviews and approves Phase 2 scope (P2-A first).
2. Owner authorises CI workflow change (`.github/workflows/ci.yml` services containers; gate behind owner approval).
3. Owner decides on TLS dependency (C2-01-T3; separate from P2-A but informational).
4. Owner decides on dev-feature gate in `Cargo.toml` (`with-server-tests`; optional, behind feature flag).
5. Owner confirms eight preserved initiation reports remain untouched.

### 9.2 Implementation Phase (After Owner Approvals)
1. **Add GitHub Actions CI job** with `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` and health checks (`.github/workflows/ci.yml`).
2. **Create new test file** `compiler/tests/ndb_server_integration_tests.rs` with exhaustive integration test suite (all scenarios from §3).
3. **Fix `compiler/src/ndb.rs`:**
   a. Maintenance-connection ordering in `db_create`/`db_drop` (bug fix: reorder so `maintenance_client` is established before `Database::open_config`).
   b. Row decoding type conversion for PostgreSQL (add int/float/bool conversion alongside `Option<String>`).
   c. Quote-aware SQL splitting (replace naive `;` split with quote-aware splitter or driver-provided multi-statement execution).
   d. `quote_ident` expansion to table/column/select/order-by identifier validation across all drivers.
4. **Update `compiler/Cargo.toml`** — add optional `with-server-tests` dev-feature gate around server-connection code; default build unaffected.
5. **Update documentation:**
   a. `docs/06-ndb.md:5` — update PostgreSQL/MySQL/MariaDB status based on integration-suite evidence.
   b. `docs/24-nxl-toml.md:158-170` — extend `DatabaseConfig` docs with new fields (`connect_timeout`, `statement_timeout`, `idle_timeout`, `pool_size`, `tls` config; `DATABASE_URL` env-var override).
6. **Run local workspace validation:**
   - `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` exit 0.
   - `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` exit 0.
   - `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` exit 0.
   - `cargo +stable-x86_64-pc-windows-msvc build --release` exit 0.
   - `cargo test --workspace --no-fail-fast` 54 targets, 1376 passed, 0 failed, 0 ignored (baseline green).
   - `cargo test --test conformance_tests` 11/11 passed.
7. **Push commit** to `origin/main`; monitor three-platform CI (Ubuntu, Windows, macOS).
8. **Record acceptance criteria evidence** (CI run ID, job conclusions, test counts).
9. **Submit for owner acceptance** — Phase 2 completion.

### 9.3 Post-Implementation (Owner Acceptance)
- If all seven acceptance criteria met, Phase 2 accepted; owner may authorise P2-B (pool hardening), P2-C (configuration/TLS), P2-D (query safety), or P2-E (backup/restore).
- If any gate fails, revert the specific change and document; no mass revert.
- Eight initiation reports remain untouched; WS-01 not implemented; LC-024 not fixed; no later C2 phase started.

---

## 10. EXIT CONDITIONS

### 10.1 Success Conditions
- **Integration suite green** on PostgreSQL 16, MySQL 8, MariaDB 11 in CI (all seven jobs SUCCESS; `test (ubuntu-latest)`, `test (windows-latest)`, `test (macos-latest)` all pass `cargo test --workspace --no-fail-fast` with ndb_server_integration_tests green).
- **Full workspace green** (54 targets, 1376 passed, 0 failed, 0 ignored; baseline).
- **All mechanical gates exit 0:** fmt, clippy -D warnings, audit, release build, conformance tests.
- **Owner accepts Phase 2 completion report** — Phase 2 accepted; may authorise P2-B through P2-E in subsequent phases.

### 10.2 Failure Conditions
- Any integration test fails on a server (PG/MySQL/MariaDB) — revert the specific ndb.rs fix and document.
- Full workspace regression (any test fails) — revert the specific change and document; no mass revert.
- Mechanical gate failure (fmt, clippy, audit, release build) — revert and document.
- Owner rejects scope — no Phase 2 implementation; report remains as-is; await new owner directions.

### 10.3 Stop Condition
- **No source code modified** until owner approval.
- **All eight preserved initiation reports** untouched.
- **WS-01 not implemented**; **LC-024 not fixed**; **no later C2 phase started**.
- **Report written locally, uncommitted** per Task 4 mandatory stop condition.

---

## 11. COMPARISON WITH ALTERNATIVE PHASE 2 OBJECTIVES

| Criterion | P2-A (Recommended) | P2-B (Pool Hardening) | P2-C (Configuration/TLS) | P2-D (Query Safety) | P2-E (Backup/Restore) |
|---|---|---|---|---|---|
| **Dependencies on Phase 1** | Yes (spec + matrix consumed) | Yes (depends on P2-A evidence) | Yes (depends on P2-A evidence) | Yes (depends on P2-A evidence) | Yes (depends on P2-A evidence) |
| **CI change required** | Yes (services containers) | Yes (maybe; pool tests) | Yes (maybe; TLS config) | Yes (maybe; new tests) | Yes (CI jobs for dump/restore) |
| **Source files affected** | 4 confirmed (ci.yml, ndb.rs, Cargo.toml, new test) | 2-3 (ndb.rs, stdlib.rs, tests) | 3-4 (ndb.rs, cli.rs, Cargo.toml, docs) | 3-4 (ndb.rs, stdlib.rs, security.rs, tests) | 3-4 (ndb.rs, cli.rs, docs, new tests) |
| **External infrastructure** | PG/MySQL/MariaDB servers in CI | SQLite baseline; servers optional | TLS-enabled test servers | PG/MySQL/MariaDB servers | PG/MySQL/MariaDB servers + dump binaries |
| **Risk level** | Medium (server availability) | Low-Medium (code defects) | Medium (TLS dependency) | Medium (identifier safety) | Medium (dump/restore bugs) |
| **Business value** | High (establishes verified driver status) | Medium (concurrency safety) | High (production config enablement) | High (identifier/SQL safety) | Medium (operational resilience) |
| **Recommended order** | **1st** (prerequisite for others) | 3rd (after P2-A evidence) | 2nd (informs P2-D) | 4th (after P2-A/C) | 5th (last) |

**P2-A is recommended as the Phase 2 objective because it is the prerequisite for all other candidates, has the highest business value (establishes verified driver status), and carries the most manageable risk profile (server container availability is the main uncertainty, mitigated by owner approval gate).**

---

## 12. EXPLICIT PROHIBITIONS (Reiterated for This Report)

Do not:
- Implement WS-01.
- Fix LC-024.
- Modify the eight preserved initiation reports.
- Commit, push or publish any files (assessment and planning only; six reports to be written locally, uncommitted per Task 4).
- Modify source code or tests (implementation unauthorised; only assessment scope documented).
- Overwrite the proposed report filenames (all six files currently non-existent; conflict check passed).
- Change acceptance criteria or exit conditions without owner approval.
- Add new dependencies or modify the CI workflow production jobs without owner authorisation.

---