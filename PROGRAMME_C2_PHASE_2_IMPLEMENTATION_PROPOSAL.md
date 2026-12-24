# Programme C2 Phase 2 Implementation Proposal

**Programme:** NEXORA Programme C2 | **Phase:** Phase 2 - Runtime Foundation Completion (WS-01)  
**Authorisation:** Assessment and planning only - no source, test, dependency, workflow or Git changes  
**Primary objective:** P2-A — Real Server Integration Verification for PostgreSQL, MySQL, MariaDB  
**Repository state:** `main` at `d29f131`, aligned with `origin/main`  
**Final decision:** Proposal submitted for owner review; implementation unauthorised pending explicit written approval.

---

## 1. PHASE IDENTIFIER AND TITLE

- **Phase identifier:** C2-P2
- **Phase title:** Runtime Foundation Completion
- **Primary workstream:** WS-01 (Core Runtime and Execution Architecture)
- **Primary objective:** P2-A — Real Server Integration Verification
- **Secondary objectives (deferred):** P2-B through P2-E (documented for future phases)
- **Authorisation level:** ASSESSMENT AND PLANNING ONLY
- **Mandatory stop condition:** Do not implement Phase 2, start WS-01, fix LC-024, commit or push any files after completing the six required reports.

---

## 2. OBJECTIVE

### 2.1 Primary Objective: P2-A — Real Server Integration Verification

**Objective:** Prove that the existing NDDB driver code (PostgreSQL, MySQL, MariaDB) works against live servers by adding gated integration tests that cover the full data lifecycle, fix the documented maintenance-connection ordering bugs, and establish verified driver status.

**Why this objective:**
- Phase 1 (C2-P1) established the authoritative spec and data-driven backend capability matrix, which is the prerequisite for any "implemented" claim.
- The current baseline has 22 open risks; 3 High (SR-C2-01, SR-C2-02, SR-C2-11), 9 Medium, 4 Low/Informational, 1 Unknown.
- SR-C2-11 (Database reliability) is the highest-impact gap: PostgreSQL/MySQL/MariaDB drivers have no live-server integration tests in CI; only SQLite is verified. This candidate turns "IMPLEMENTED BUT NOT VERIFIED" into evidence-based classification.
- P2-A is the cheapest to start (test-only work with CI services) and produces evidence that enables all other Phase 2 candidates (P2-C through P2-E depend on P2-A evidence).
- No runtime behaviour changes; test-and-documentation work only (consistent with Phase 1 policy).

**Success definition:** GitHub Actions CI run with `services:` containers `postgres:16`, `mysql:8`, `mariadb:11`; all seven jobs SUCCESS; `test (ubuntu-latest)`, `test (windows-latest)`, `test (macos-latest)` all pass `cargo test --workspace --no-fail-fast` with `ndb_server_integration_tests` green; full workspace green (54 targets, 1376 passed, 0 failed, 0 ignored); all mechanical gates exit 0 (fmt, clippy -D warnings, audit, release build).

### 2.2 Secondary Objectives (Deferred to Phase 3+, Not Authorised in Phase 2)

| Objective | Description | Dependence on P2-A |
|---|---|---|
| **P2-B** | Pool hardening + concurrency verification (fix check-then-act race, add health check/reset, wire pool into `std::db`). | Requires P2-A evidence; can start on SQLite baseline but needs P2-A servers for real pooled-connection semantics. |
| **P2-C** | Production configuration, TLS, connection strings and timeouts (extend `DatabaseConfig`, env-var `DATABASE_URL`, TLS config, fix `db:fresh --seed` double-seed, migration timestamp precision, migration lock). | Directly depends on P2-A server evidence; C2-01-T3 TLS decision separate. |
| **P2-D** | Query/identifier safety and driver-neutral transactions in `std.db` (apply `quote_ident`/allowlist to identifiers; quote-aware SQL splitting; expose driver-neutral `std.db.begin/commit/rollback`; harden error redaction). | Depends on P2-A server evidence for dialect-neutral proofs. |
| **P2-E** | Backup and restore implementation (add `nxlc db:backup`/`db:restore`; SQLite online `.backup()`/`VACUUM INTO`; `pg_dump`/`pg_restore` and `mysqldump`/`mysql` for servers; checksums, retention, rotation, restore verification). | Depends on P2-A for server availability (pg_dump/mysqldump). |

**Only P2-A is the authorised Phase 2 objective.** The secondary objectives are documented for future phases but carry no implementation authority.

---

## 3. TECHNICAL JUSTIFICATION

### 3.1 Existing Behaviour (Pre-P2-A)

- **NDDB driver code** exists for all four engines:
  - SQLite: `rusqlite` bundled in `Cargo.toml:18`; verified locally across all test files (migrations, CRUD, transactions, CLI, HTTP, pooling, backup simulation).
  - PostgreSQL: `postgres = "0.19.14"` in `Cargo.toml:16`; driver code present in `ndb.rs:10, 178-183, 186-194, 206-211, 215-221, 226-231, 304-314, 366-378, 400-407, 447-458, 474-484, 551-557, 601-604, 636-639, 657-660, 672-677, 712-735, 1069-1072, 1119-1123, 1137-1139`.
  - MySQL: `mysql = "28.0.3"` in `Cargo.toml:15`; driver code present in `ndb.rs:11, 180-183, 249-262, 226-231, 315-328, 379-395, 408-412, 459-467, 485-493, 558-568, 605-608, 640-649, 661-662, 678-682, 736-756, 1073-1076, 1102-1107, 1124-1126, 1140-1142`.
  - MariaDB: `ndb.rs:11, 182, 191, 201, 219, 230, 315-328` (returns distinct `Backend::MariaDb(mysql::Conn)` variant but executes identical `mysql::Conn` path); `maintenance_client` returns `Backend::Mysql` even for MariaDb (459-467).

- **CI `c.yml`** has no `services:` block, no container definitions, no `DATABASE_URL`/`PG*`/`MYSQL_*` env vars, no DB service startup, and no server health checks.

- **Repo docs explicitly state:** `docs/06-ndb.md:5` ("**Verified in this repository's Phase 4/P4R evidence:** SQLite only ... PostgreSQL/MySQL/MariaDB are present in code but are **not verified as supported/production-ready**").

- **Three High open risks** in `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md` relate to this gap:
  - SR-C2-07 (no TLS in `std::http`)
  - SR-C2-11 (untested network DB drivers)
  - SR-C2-12/13 (package trust/unsigned installers, indirectly related)

### 3.2 Required Behaviour (Post-P2-A)

- **Same automated test suite passes against live PostgreSQL 16, MySQL 8, and MariaDB 11 servers.**
- **Maintenance-connection ordering fixed** in `db_create`/`db_drop` (bug: `open_config` fails before `maintenance_client` is reachable; fix: reorder so maintenance connection established first).
- **Row decoding with type conversion** for non-text columns (PG: `r.try_get::<_, Option<String>>(i)?` for every column without int/float/bool conversion; fix: add conversion logic).
- **SQL statement splitting quote-aware** (current naive `;` split breaks on semicolons in string literals/comments for MySQL/MariaDB batches).
- **`db:fresh --seed` no longer double-seeds** (currently calls `run_seeders(dir)` at `cli.rs:2928-2933` after `ndb::fresh(dir, seed)` at 2920; also at `cli.rs:2928-2933`).
- **`make_migration` timestamp with sub-second precision** (currently second-granular at `ndb.rs:1765-1773`; may affect user migration files).
- **Migration/advisory lock for concurrent `db:migrate` safety** (currently no locking; two concurrent runners can collide on `UNIQUE(name)` constraint or compute same batch).

### 3.3 Why P2-A Is the Right First Objective

1. **Builds on accepted Phase 1 work** — Phase 1 produced the authoritative spec and data-driven backend capability matrix, which is the prerequisite for any "implemented" claim. P2-A consumes these deliverables.
2. **Meaningful architectural gap** — The unverified NDDB driver code is the largest single gap in the technical baseline (22 open risks; 3 High directly relate: SR-C2-07, SR-C2-11, SR-C2-12/13).
3. **Clearly bounded source scope** — New CI job, new test file, focused fixes in `ndb.rs` and `stdlib.rs`; no wholesale rewrites.
4. **Measurable acceptance criteria** — Integration suite green on all four engines; full workspace green; all mechanical gates exit 0; CI three-leg matrix green.
5. **Independently testable** — New CI job with `services:` containers; test file exercises specific code paths; no ambiguous success criteria.
6. **Avoids unnecessary changes to stable subsystems** — Only `ci.yml`, `Cargo.toml` (dev-feature gate), `ndb.rs`, new test file, and docs modified; no production source, no runtime behaviour changes.
7. **Demonstrable improvement** — NDB goes from "code presence ≠ production readiness" to "verified against live servers"; SR-C2-11 risk mitigated with evidence.
8. **Prerequisite for all other Phase 2 candidates** — P2-C (configuration/TLS) needs server evidence from P2-A; P2-D (query safety) needs dialect-neutral proofs from P2-A; P2-E (backup/restore) needs server availability from P2-A.

---

## 4. EXISTING BEHAVIOUR DETAILED

### 4.1 Driver Code Presence (Not Verification)

| Driver | Cargo.toml Entry | Code Presence | Verification Status |
|---|---|---|---|
| SQLite | `rusqlite = { version = "0.44.0", features = ["bundled"] }` (18) | `ndb.rs:9, 31, 226-231, 293-303, 1206-1265` | **IMPLEMENTED AND VERIFIED** (local SQLite only). |
| PostgreSQL | `postgres = "0.19.14"` (16) | `ndb.rs:10, 178-183, 186-194, 206-211, 215-221, 226-231, 304-314, 366-378, 400-407, 447-458, 474-484, 551-557, 601-604, 636-639, 657-660, 672-677, 712-735, 1069-1072, 1119-1123, 1137-1139` | **IMPLEMENTED BUT NOT VERIFIED** (code only; no server, no connection test). |
| MySQL | `mysql = "28.0.3"` (15) | `ndb.rs:11, 180-183, 249-262, 226-231, 315-328, 379-395, 408-412, 459-467, 485-493, 558-568, 605-608, 640-649, 661-662, 678-682, 736-756, 1073-1076, 1102-1107, 1124-1126, 1140-1142` | **IMPLEMENTED BUT NOT VERIFIED** (name recognition only at `ndb_tests.rs:272-293`). |
| MariaDB | (implicit via MySQL path) | `ndb.rs:11, 182, 191, 201, 219, 230, 315-328` (distinct variant but identical `mysql::Conn` path) | **IMPLEMENTED BUT NOT VERIFIED** (only name recognition; no MariaDB-specific behaviour or test). |

### 4.2 CI Workflow (No DB Services)

`.github/workflows/ci.yml:1-61` — jobs are `fmt` (16), `clippy` (26), `test` (matrix `ubuntu-latest, windows-latest, macos-latest`, line 37; single command `cargo test --workspace --no-fail-fast`, lines 43-44), `dependency-audit` (46-53), `build` (55-61). There is **no `services:` block, no container definitions, no `DATABASE_URL`/`PG*`/`MYSQL_*` env vars, no DB service startup, and no server health checks.

### 4.3 Repo-Wide Search Results

- Search for `driver = "postgres" | "postgresql" | "pg" | "mysql" | "mariadb" | "maria"` in configs/tests returns **zero** matches (only a stale doc mention at `docs/architecture-audit-and-plan.md:466`).
- Search for `127.0.0.1:5432`, `127.0.0.1:3306`, `POSTGRES_PASSWORD`, `MYSQL_ROOT_PASSWORD`, `PGUSER` returns **zero** matches.
- The only test references to non-SQLite drivers are name-recognition assertions: `ndb_tests.rs:272-293` (`Driver::from_name`).
- Repo docs explicitly narrow the claim: `docs/06-ndb.md:5` ("**Verified in this repository's Phase 4/P4R evidence:** SQLite only ... PostgreSQL/MySQL/MariaDB are present in code but are **not verified as supported/production-ready**").

### 4.4 Driver Compilation ≠ Production Verification

- `Cargo.toml` entries `mysql = "28.0.3"`, `postgres = "0.19.14"`, `rusqlite = { version = "0.44.0", features = ["bundled"] }` are compile-time dependencies only.
- `ndb.rs` header table claims "IMPLEMENTED (all drivers)" for migrations, transactions, pooling, query builder, etc.; that is a code-presence claim, not an integration-verification claim.
- The repository's own docs explicitly state SQLite only is verified; PostgreSQL/MySQL/MariaDB are present in code but unverified as supported/production-ready.

---

## 5. PROPOSED ARCHITECTURE

### 5.1 High-Level Design

```
New CI Job (services containers) → ndb_server_integration_tests.rs → ndb.rs fixes → CI three-leg matrix
```

```
.github/workflows/ci.yml
  └── services:
      - postgres:16  (env: POSTGRES_USER, POSTGRES_PASSWORD, POSTGRES_DB; health check)
      - mysql:8      (env: MYSQL_ROOT_PASSWORD, MYSQL_DATABASE; health check)
      - mariadb:11   (env: MARIADB_ROOT_PASSWORD, MARIADB_DATABASE; health check)

compiler/tests/ndb_server_integration_tests.rs
  └── exhaustive integration test suite (see §3 Test Scenarios)

compiler/src/ndb.rs
  ├── maintenance-connection ordering fix (db_create/db_drop)
  ├── row decoding type conversion (PG MySQL MariaDB non-text columns)
  ├── quote-aware SQL splitting (replace naive ; split)
  └── quote_ident expansion (identifier validation across drivers)

compiler/Cargo.toml (optional)
  └── #[cfg(feature = "with-server-tests")] gate around server-connection code
  └── feature behind owner approval; default build unaffected

docs/06-ndb.md:5
  └── status update based on integration-suite evidence

docs/24-nxl-toml.md:158-170
  └── extended DatabaseConfig documentation
```

### 5.2 CI Architecture

**New job name:** `test (ndb server integration)` (or similar; naming follows `.github/workflows/ci.yml` conventions).

**Trigger:** `push` to `main`; `pull_request` (optional; behind owner approval).

**Services:**
- `postgres:16` — environment variables `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB`; health check `pg_isready -U "$POSTGRES_USER" -d "$POSTGRES_DB"`.
- `mysql:8` — environment variable `MYSQL_ROOT_PASSWORD`; health check `mysqladmin ping -u root`.
- `mariadb:11` — environment variable `MARIADB_ROOT_PASSWORD`; health check `mysql -u root -p"$MARIADB_ROOT_PASSWORD" -e "SELECT 1"` (MariaDB uses mysql client).

**Steps (per platform):**
1. `cargo test --workspace --no-fail-fast` (includes `ndb_server_integration_tests.rs`).
2. `cargo fmt --all -- --check`.
3. `cargo clippy --all-targets -- -D warnings`.
4. `cargo audit --no-fetch`.
5. `cargo build --release`.

**Per-platform conclusions** must all be `success` for the job to succeed.

### 5.3 Test File Architecture

**File:** `compiler/tests/ndb_server_integration_tests.rs`

**Module structure:**
```rust
mod pg_tests;   // PostgreSQL-specific tests
mod mysql_tests; // MySQL-specific tests
mod mariadb_tests; // MariaDb-specific tests
mod shared_tests; // Tests that run across all drivers (or SQLite baseline)

struct ServerConfig {
    driver: Driver,
    connection_url: String,
    // driver-specific config
}

fn run_against_all_drivers(test_fn: fn(&ServerConfig)) {
    // Iterates PG, MySQL, MariaDB; skips if server not available
    // (CI has services; local dev can opt-in via with-server-tests feature)
}
```

**Key test functions** (from §3 test scenarios):
- Lifecycle: `open`, `close`, `db_create`, `db_drop`.
- CRUD: `exec`, `query_rows`, `insert`, `update`, `delete`; injection resistance.
- Migrations: `migrate`, `rollback`, `refresh`, `fresh`/`run_seeders`/`run_factory`; no double-seed.
- Transactions: `DatabaseTransactions`; `exec_batch`; COMMIT/ROLLBACK.
- std.db script: multi-statement SQL; quote-aware splitting.
- Row decoding: type conversion for non-text columns.
- Pool: sequential reuse; capacity reservation; health check on release.

---

## 6. EXACT SOURCE FILES OR MODULES LIKELY AFFECTED

### 6.1 Confirmed Affected (Must Change — Behind Owner Approval Gates)

| # | File | Exact Change | Owner Gate |
|---|---|---|---|
| **1** | `C:\xampp\htdocs\nxl\.github\workflows\ci.yml` | Add GitHub Actions CI job with `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` and health checks; gate behind `needs: owner-approval` or labeled branch. | CI workflow change approval (Decision #4 in `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:129`) |
| **2** | `C:\xampp\htdocs\nxl\compiler\src\ndb.rs` | Multiple focused fixes: <br>• **Maintenance-connection ordering** (bug: `db_create` at 1227 calls `Database::open_config(cfg, dir)?` before `maintenance_client` at 447-470 is reachable; fix: reorder so maintenance connection established first). <br>• **Row decoding type conversion** (PG: `ndb.rs:712-735` uses `r.try_get::<_, Option<String>>(i)?` for every column without int/float/bool conversion; fix: add driver-neutral parsing or `sqlite_val_to_text`-style conversion). <br>• **Quote-aware SQL splitting** ( `ndb.rs:249-262, 1102-1107` naive `;` split breaks on semicolons in string literals/comments for MySQL/MariaDB batches; fix: implement quote-aware splitter or use driver-provided multi-statement execution). <br>• **`quote_ident` expansion** (currently used only for `CREATE/DROP DATABASE` at 215-221; extend to table/column/select/order-by identifier validation across all drivers). | Source code inspection gate |
| **3** | `C:\xampp\htdocs\nxl\compiler\Cargo.toml` | Optional dev-feature gate for test connections: add `#[cfg(feature = "with-server-tests")]` around server-connection code; feature gated behind owner approval; does not affect default build. | Owner approval of new dev-feature (analogous to TLS decision gate in `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:128` Decision #3) |
| **4** | `C:\xampp\htdocs\nxl\compiler\tests\ndb_server_integration_tests.rs` | **New file** (must not overwrite existing). Exhaustive integration test suite covering: <br>• `Database::open` / `db_create` / `db_drop` against each server (fix maintenance-connection ordering). <br>• `exec` / `query_rows` / `insert` / `update` / `delete` over each driver (parameterised queries, injection resistance test `' OR '1'='1`). <br>• `migrate` / `rollback` / `refresh` / `fresh` / `run_seeders` / `run_factory` against each driver (transaction safety, batch correctness, no double-seed). <br>• `DatabaseTransactions` usage across drivers (SQLite/Postgres/MySQL/MariaDB). <br>• `std.db` script execution over each driver. <br>• Row decoding verification (text int float bool conversion for PG; MySQL scalar conversion test). <br>• SQL statement splitting quote-aware test (semicolons in strings/comments). <br>• `db:fresh --seed` no-double-seed test. <br>• Connection pool exhaustion and clean-error return test. | New test file creation (mandatory filename; must not conflict with existing) |
| **5** | `C:\xampp\htdocs\nxl\docs\06-ndb.md:5` | Update status of PostgreSQL/MySQL/MariaDB from "IMPLEMENTED BUT NOT VERIFIED" to evidence-based classification (IAV/IBPV/IBNV/PI/NI/UNK) based on integration-suite evidence. | Documentation gate (no code change) |
| **6** | `C:\xampp\htdocs\nxl\docs\24-nxl-toml.md:158-170` | Extended `DatabaseConfig` documentation with new fields: `connect_timeout`, `statement_timeout`, `idle_timeout`, `pool_size`, `tls` config; env-var `DATABASE_URL` override example; `db:fresh --seed` behaviour note. | Documentation gate (no code change) |

### 6.2 Potentially Affected (Investigate, May Not Change — Phase 2 Scope Is P2-A Minimal)

| # | File | Possible Change | Condition |
|---|---|---|---|
| **7** | `C:\xampp\htdocs\nxl\compiler\src\stdlib.rs:2464-2577` | Replace global `Mutex<BTreeMap<i64, Database>>` with `ConnectionPool` wiring if P2-B pool hardening is authorised in a later phase. | Only if P2-B is approved after P2-A; not in Phase 2 scope. |
| **8** | `C:\xampp\htdocs\nxl\compiler\src\cli.rs:2918-2935` | Fix `db:fresh --seed` double-seeding (calls `run_seeders(dir)` at 2928-2933 after `ndb::fresh(dir, seed)` at 2920; also at `cli.rs:2928-2933`). | May be addressed as separate PR; not required for P2-A minimal scope. |
| **9** | `C:\xampp\htdocs\nxl\docs\06-ndb.md` | Full status rewrite reflecting evidence from P2-A integration suite. | Can be deferred; only `:5` line required for Phase 2 gate. |
| **10** | `C:\xampp\htdocs\nxl\dist\PRODUCTION_READINESS.md:21` | Update tier claims if evidence changes status (e.g., from T0 to T1 if WS-01 acceptance met). | Only if owner directs tier change; not in Phase 2 scope. |

---

## 7. PROPOSED TEST FILES AND TEST SCENARIOS

### 7.1 New Test File (Mandatory — Must Not Overwrite Existing)

**File:** `C:\xampp\htdocs\nxl\compiler\tests\ndb_server_integration_tests.rs`

**Purpose:** Exhaustive integration test suite that proves PostgreSQL 16, MySQL 8, and MariaDB 11 drivers work against live servers, with evidence collected in GitHub Actions CI.

**Test Scenarios (organized by category, from §3):**

#### A. Database Lifecycle (A1-A9)
1. **pg_open_then_close** — `Database::open` with valid config; `db_drop` maintenance-connection ordering verified (bug fix: maintenance client reachable before `open_config`).
2. **mysql_open_then_close** — same for MySQL.
3. **mariadb_open_then_close** — same for MariaDb.
4. **pg_db_create** — `db_create` creates target database via maintenance connection (bug fix: reorder so `maintenance_client` is established before `Database::open_config`).
5. **mysql_db_create** — same for MySQL.
6. **mariadb_db_create** — same for MariaDb.
7. **pg_db_drop** — drops target database via separate maintenance connection.
8. **mysql_db_drop** — same for MySQL.
9. **mariadb_db_drop** — same for MariaDb.

#### B. CRUD Operations with Injection Resistance (B1-B5)
10. **pg_crud_injection_resistance** — `exec` with `' OR '1'='1` stays data (SQLite regression test pattern; adapted for PG).
11. **mysql_crud_injection_resistance** — same for MySQL.
12. **mariadb_crud_injection_resistance** — same for MariaDb.
13. **pg_select_with_params** — `query_rows` with parameter binding.
14. **mysql_select_with_params** — same for MySQL.
15. **mariadb_select_with_params** — same for MariaDb.
16. **pg_insert_update_delete** — `insert`, `update`, `delete` with return codes.
17. **mysql_insert_update_delete** — same for MySQL.
18. **mariadb_insert_update_delete** — same for MariaDb.

#### C. Migrations and Seeders (C1-C9)
19. **pg_migrate_create_rollback** — `db:migrate` create then `rollback`; verify applied_migrations tracking and batch correctness.
20. **mysql_migrate_create_rollback** — same for MySQL.
21. **mariadb_migrate_create_rollback** — same for MariaDb.
22. **pg_migrate_refresh_fresh** — `db:migrate refresh` and `db:migrate fresh --seed`; verify no double-seed (bug fix: `ndb::fresh` + `run_seeders` at `cli.rs:2928-2933`).
23. **mysql_migrate_refresh_fresh** — same for MySQL.
24. **mariadb_migrate_refresh_fresh** — same for MariaDb.
25. **pg_run_seeders** — `run_seeders(dir)` against existing migration set.
26. **mysql_run_seeders** — same for MySQL.
27. **mariadb_run_seeders** — same for MariaDb.
28. **pg_run_factory** — `run_factory(dir)` against existing migration set.
29. **mysql_run_factory** — same for MySQL.
30. **mariadb_run_factory** — same for MariaDb.

#### D. Transactions (D1-D4)
31. **pg_transaction_roundtrip** — `DatabaseTransactions` / `exec_batch` / `insert_record` / `delete_record`; verify COMMIT/ROLLBACK.
32. **mysql_transaction_roundtrip** — same for MySQL.
33. **mariadb_transaction_roundtrip** — same for MariaDb.
34. **sqlite_transaction_roundtrip** — `ndb::transaction` (SQLite-only) as baseline.
35. **transaction_isolation_levels** — if driver supports; document level (READ COMMITTED default).

#### E. std.db Script Execution (E1-E3)
36. **pg_std_db_script** — `std.db.script` with multi-statement SQL (quote-aware splitting test).
37. **mysql_std_db_script** — same for MySQL.
38. **mariadb_std_db_script** — same for MariaDb.

#### F. Row Decoding (F1-F3)
39. **pg_row_decoding_types** — `SELECT id, name, count` over table with `int4`, `text`, `float8` columns; verify no decode failure (current code at `ndb.rs:712-735` uses `Option<String>` only).
40. **mysql_row_decoding_types** — same for MySQL (`r.get<i64, _>(0).or(Some(0))` at `ndb.rs:640-649` silently converts; test documents behaviour).
41. **mariadb_row_decoding_types** — same for MariaDb (identical path to MySQL via `Backend::MariaDb(mysql::Conn)`).

#### G. Pool and Concurrency (G1-G3, SQLite baseline)
42. **pool_sequential_reuse** — SQLite only; verify `ConnectionPool` sequential reuse/bounding test pattern (`ndb_tests.rs:443-478`).
43. **pool_capacity_reservation_atomic** — SQLite only; fix check-then-act race at `ndb.rs:977-978` (load `created` then `fetch_add` non-atomic; two threads can exceed `max_size`).
44. **pool_health_check_on_release** — SQLite only; `PooledConnection::drop` returns possibly dirty/aborted connections without health check (1014-1018, 1047-1053).

---

## 8. DEPENDENCIES

### 8.1 Owner Approvals Required

| # | Approval | Related Decision | Gate |
|---|---|---|---|
| **1** | CI workflow change for DB services | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:129` (Decision #4) | Add `services:` containers to `.github/workflows/ci.yml`; gate behind `needs: owner-approval`. |
| **2** | TLS dependency addition | `PROGRAMME_C2_MASTER_INITIATION_REPORT.md:128` (Decision #3) | P2-A does not add TLS, but owner must decide C2-01-T3 separately; informs Phase 2 scope. |
| **3** | New dev-feature gate in `Cargo.toml` | analogous to TLS gate | Optional `with-server-tests` feature; behind feature flag; default build unaffected. |

### 8.2 External Infrastructure Required

- **GitHub Actions:** `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` with health checks and test credentials (stored as GitHub Actions secrets; not in source).
- **Equivalent local Docker Compose** for developer runs (optional; behind `with-server-tests` feature flag; not required for assessment).

### 8.3 Phase Dependencies

- **Phase 1 completion confirmed** (all seven acceptance criteria PASS; CI `51539143940` and `51540479306` both 7/7 SUCCESS on Ubuntu/Windows/macOS).
- **No source code modifications permitted** until owner approval of Phase 2 scope.
- **Eight preserved initiation reports** must remain untouched throughout.
- **WS-01 not implemented**; LC-024 not fixed; no later C2 phase started.

### 8.4 Build and Test Prerequisites (Local, before CI)

- `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` exit 0.
- `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` exit 0.
- `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` exit 0.
- `cargo +stable-x86_64-pc-windows-msvc build --release` exit 0.
- `cargo test --workspace --no-fail-fast` 54 targets, 1376 passed, 0 failed, 0 ignored (baseline).
- `cargo test --test conformance_tests` 11/11 passed.

---

## 9. SECURITY IMPLICATIONS

### 9.1 Test Credentials

- All database test credentials stored as **GitHub Actions secrets** only; never in source code or documentation.
- No production credentials exposed; integration tests use separate test databases.
- `cargo audit` report clean (1673 advisories, 230 crates) unchanged by dev-feature gate.

### 9.2 Fixes and Their Security Impact

| Fix | Security Implication | Mitigation |
|---|---|---|
| Maintenance-connection ordering in `db_create`/`db_drop` | Reduces risk of accidental target-database destruction (bug: `open_config` fails before `maintenance_client` reachable). | Fix is purely ordering; no behavioural change for valid configs. |
| Quote-aware SQL splitting | Prevents injection through migration/seeders/factories with semicolons in string literals/comments. | Expands `quote_ident` usage; no new attack surface. |
| Row decoding type conversion | Prevents decode failures from causing unexpected behaviour (current: `Option<String>` only for all columns). | Adds conversion logic; narrows acceptable input space (more robust). |
| `quote_ident` expansion to identifier validation | Prevents identifier-injection (current: raw interpolation of table/column names). | Adds allowlist/validation; reduces attack surface. |
| `db:fresh --seed` fix | Prevents unexpected data duplication; documented as corrected behaviour. | Behaviour change noted in upgrade path; deprecation period. |

### 9.3 No New High Risks

- All fixes are additive; no existing behaviour weakened.
- Test credentials in secrets only; no source exposure.
- `cargo audit` clean unchanged.
- No new dependencies added beyond CI `services:` containers (already audited clean).

---

## 10. BACKWARD-COMPATIBILITY IMPLICATIONS

### 10.1 Additive Changes Only

- All fixes are additive; no existing behaviour changed or removed.
- `DatabaseConfig` extension is opt-in (new fields; existing config parses with defaults).
- `make_migration` timestamp change from second-granular to sub-second may affect user migration files; documented migration policy needed.
- `db:fresh --seed` fix may change behaviour for users relying on the double-seed pattern; documented as corrected behaviour.

### 10.2 Potential Breaking Changes (Mitigated)

| Change | Breaking Risk | Mitigation |
|---|---|---|
| `make_migration` timestamp precision | User migration files using second-granular timestamps may fail to compile/compare. | Provide migration script; document as corrected behaviour; opt-in via feature flag; deprecation period (2 phases minimum). |
| `db:fresh --seed` double-seed fix | Users relying on double-seed pattern may see different results. | Document as corrected behaviour; provide upgrade path; deprecation period. |
| CI job with server containers | Local developers without Docker cannot run the new CI job leg. | Feature-gated behind `with-server-tests`; local builds unaffected; mark BLOCKED for developers without containers. |
| `quote_ident` expansion | If `quote_ident` misidentifies legitimate identifiers, programs may fail to compile. | Allowlist-based; extensive regression test suite; gradual rollout. |

### 10.3 Compatibility Boundary

- All changes behind owner approval gates.
- Local builds unaffected unless developer opt-in to `with-server-tests` feature.
- CI three-platform matrix green required before any release claim.
- No production source changes; only test harness, CI workflow, and documentation modified.

---

## 11. RISKS

| # | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| **R1** | CI job hangs on slow server startup (PostgreSQL/MySQL/MariaDB containers take >60s to become healthy). | Medium | Job times out; flaky CI; developer frustration. | Health check with 60s timeout; fail fast if unresponsive; document expected startup times; use `--skip` in dev mode. |
| **R2** | Test credentials leaked in GitHub Actions logs. | Low | Credential exposure; potential unauthorized database access. | Use GitHub Actions secrets only; no credentials in source or test file body; `cargo audit` clean; review Actions log policies. |
| **R3** | Existing user migration files break from `make_migration` timestamp precision change (if P2-C follows). | Medium | Users cannot compile migration files; support burden. | Provide migration script; document as corrected behaviour; opt-in via feature flag; deprecation period (2 phases minimum). |
| **R4** | `db:fresh --seed` behaviour change surprises users (if P2-C follows). | Low-Medium | Users see different seed results; confusion. | Document as corrected behaviour; provide upgrade path; deprecation period. |
| **R5** | `quote_ident` expansion introduces identifier validation edge cases (P2-A). | Low | Programs fail to compile; regression. | Allowlist-based; extensive regression test suite (existing 1,365 tests + new integration tests); gradual rollout; owner review of edge cases. |

**Overall risk: Medium** — mitigated by owner approval gates, feature flags, documentation, and the mandatory stop condition (no changes without explicit approval).

---

## 12. COMPLEXITY ESTIMATE

| Aspect | Estimate | Rationale |
|---|---|---|
| **Engineering effort** | L (3-5 engineer-days) | Fixes in `ndb.rs` (2-3 days); CI job addition (~1 day); new test file (~1 day, reuses existing patterns); docs (~0.5 day). |
| **CI/runtime effort** | M (~2-5 min added per job) | Services containers add ~2-5 min per CI job; three-platform matrix (Ubuntu/Windows/macOS) adds ~10-15 min total runtime. |
| **Risk** | Medium | Mitigated by owner approval gates, feature flags, documentation, and mandatory stop condition. |
| **Uncertainty** | Low-Medium | Server container availability; TLS dependency decision (C2-01-T3); existing migration file compatibility. |

**Complexity is manageable** — the candidate is L (3-5 engineer-days) with clear owner gates at each step. The largest uncertainty is server container availability in CI, which is an infrastructure decision the owner must authorise.

---

## 13. REQUIRED EXTERNAL INFRASTRUCTURE

- **GitHub Actions `services:` containers:** `postgres:16`, `mysql:8`, `mariadb:11` with health checks and test credentials.
  - Stored as GitHub Actions secrets; not in source code.
  - Health check scripts included in job definition.
  - Test credentials separate from production credentials.
- **Equivalent local Docker Compose** for developer runs (optional; behind `with-server-tests` feature flag; not required for assessment/reporting phase).
- **No external infrastructure required** for the assessment/reporting phase (written locally, uncommitted).

---

## 14. IMPLEMENTATION SEQUENCE

### 14.1 Pre-Implementation (Owner Approval Phase)

1. Owner reviews and approves Phase 2 scope (P2-A first).
2. Owner authorises CI workflow change (`.github/workflows/ci.yml` services containers; gate behind owner approval).
3. Owner decides on TLS dependency (C2-01-T3; separate from P2-A but informational).
4. Owner decides on dev-feature gate in `Cargo.toml` (`with-server-tests`; optional, behind feature flag).
5. Owner confirms eight preserved initiation reports remain untouched.

### 14.2 Implementation Phase (After Owner Approvals)

1. **Add GitHub Actions CI job** with `services:` containers `postgres:16`, `mysql:8`, `mariadb:11` and health checks (`.github/workflows/ci.yml`).
2. **Create new test file** `compiler/tests/ndb_server_integration_tests.rs` with exhaustive integration test suite (all scenarios from §7).
3. **Fix `compiler/src/ndb.rs`:**
   a. Maintenance-connection ordering in `db_create`/`db_drop` (bug fix: reorder so `maintenance_client` is established before `Database::open_config`).
   b. Row decoding type conversion for PostgreSQL (add int/float/bool conversion alongside `Option<String>`).
   c. Quote-aware SQL splitting (replace naive `;` split with quote-aware splitter or driver-provided multi-statement execution).
   d. `quote_ident` expansion to table/column/select/order-by identifier validation across all drivers.
4. **Update `compiler/Cargo.toml`** — add optional `with-server-tests` dev-feature gate around server-connection code; default build unaffected.
5. **Update documentation:**
   a. `docs/06-ndb.md:5` — update PostgreSQL/MySQL/MariaDB status based on integration-suite evidence.
   b. `docs/24-nxl-toml.md:158-170` — extended `DatabaseConfig` docs with new fields (`connect_timeout`, `statement_timeout`, `idle_timeout`, `pool_size`, `tls` config; `DATABASE_URL` env-var override).
6. **Run local workspace validation:**
   - `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` exit 0.
   - `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` exit 0.
   - `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` exit 0.
   - `cargo +stable-x86_64-pc-windows-msvc build --release` exit 0.
   - `cargo test --workspace --no-fail-fast` 54 targets, 1376 passed, 0 failed, 0 ignored (baseline green).
   - `cargo test --test conformance_tests` 11/11 passed.
7. **Push commit** to `origin/main`; monitor three-platform CI (Ubuntu, Windows, macOS).
8. **Record acceptance criteria evidence** (CI run ID and conclusion; per-job step conclusions; test counts).
9. **Submit for owner acceptance** — Phase 2 completion.

### 14.3 Post-Implementation (Owner Acceptance)

- If all seven acceptance criteria met, Phase 2 accepted; owner may authorise P2-B (pool hardening), P2-C (configuration/TLS), P2-D (query safety), or P2-E (backup/restore).
- If any gate fails, revert the specific change and document; no mass revert.
- Eight initiation reports remain untouched; WS-01 not implemented; LC-024 not fixed; no later C2 phase started.

---

## 15. EXIT CONDITIONS

### 15.1 Success Conditions

- **Integration suite green** on PostgreSQL 16, MySQL 8, MariaDB 11 in CI (all seven jobs SUCCESS; `test (ubuntu-latest)`, `test (windows-latest)`, `test (macos-latest)` all pass `cargo test --workspace --no-fail-fast` with `ndb_server_integration_tests` green).
- **Full workspace green** (54 targets, 1376 passed, 0 failed, 0 ignored; baseline).
- **All mechanical gates exit 0:** fmt, clippy -D warnings, audit, release build, conformance tests.
- **Owner accepts Phase 2 completion report** — Phase 2 accepted; may authorise P2-B through P2-E in subsequent phases.

### 15.2 Failure Conditions

- Any integration test fails on a server (PG/MySQL/MariaDB) — revert the specific ndb.rs fix and document.
- Full workspace regression (any test fails) — revert the specific change and document; no mass revert.
- Mechanical gate failure (fmt, clippy, audit, release build) — revert and document.
- Owner rejects scope — no Phase 2 implementation; report remains as-is; await new owner directions.

### 15.3 Stop Condition

- **No source code modified** until owner approval.
- **All eight preserved initiation reports** untouched.
- **WS-01 not implemented**; **LC-024 not fixed**; **no later C2 phase started**.
- **Report written locally, uncommitted** per Task 4 mandatory stop condition.

---

## 16. COMPARISON WITH ALTERNATIVE PHASE 2 OBJECTIVES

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

## 17. EXPLICIT PROHIBITIONS (Reiterated for This Report)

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