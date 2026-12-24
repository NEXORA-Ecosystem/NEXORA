# Programme C2 Phase 2 Acceptance Criteria

**Programme:** NEXORA Programme C2 | **Phase:** Phase 2 - Runtime Foundation Completion (WS-01)  
**Primary objective:** P2-A — Real Server Integration Verification for PostgreSQL, MySQL, MariaDB  
**Authorisation:** Assessment and planning only - no source, test, dependency, workflow or Git changes  
**Final decision:** Acceptance criteria recorded; implementation unauthorised pending owner approval.

---

## 1. FUNCTIONAL CORRECTNESS

### 1.1 Criterion: Integration Suite Green on All Four Engines in CI

- **Description:** GitHub Actions CI run with `services:` containers `postgres:16`, `mysql:8`, `mariadb:11`; all seven jobs SUCCESS; `test (ubuntu-latest)`, `test (windows-latest)`, `test (macos-latest)` all pass `cargo test --workspace --no-fail-fast` with `ndb_server_integration_tests` green.
- **Evidence:** GitHub Actions run ID and conclusion; per-job step conclusions visible; three-platform matrix green.
- **Threshold:** 3/3 platform legs pass; no job conclusion `failure` or `cancelled`; `ndb_server_integration_tests` suite green on all four engines (PostgreSQL, MySQL, MariaDB, SQLite baseline).

### 1.2 Criterion: Full Workspace Green (Baseline Preservation)

- **Description:** `cargo test --workspace --no-fail-fast` 54 targets, 1376 passed, 0 failed, 0 ignored (same as baseline).
- **Evidence:** Exact test count and outcome distribution; `cargo test --workspace --no-fail-fast` output.
- **Threshold:** Zero failures; no test weakened or removed from existing suite; baseline (1376/1376) preserved.

### 1.3 Criterion: Conformance Harness Green

- **Description:** `cargo test --test conformance_tests` 11/11 passed.
- **Evidence:** Exact test outcome; conformance harness must not be weakened.
- **Threshold:** 11/11 passed; no test modified or removed.

---

## 2. REGRESSION PROTECTION

### 2.1 Criterion: Formatting

- **Criterion:** `cargo fmt --all -- --check` exit 0.
- **Evidence:** Exact exit code 0; no file changes outside `specifications/` and `docs/` (which have pre-existing CRLF notes).

### 2.2 Criterion: Clippy

- **Criterion:** `cargo clippy --all-targets -- -D warnings` exit 0.
- **Evidence:** Exact exit code 0; no new warnings in any target.

### 2.3 Criterion: Dependency Audit

- **Criterion:** `cargo audit --no-fetch` exit 0, no new advisories.
- **Evidence:** Exact exit code 0; audit report same or fewer advisories than baseline (1673, 230 crates).

### 2.4 Criterion: Release Build

- **Criterion:** `cargo build --release` exit 0.
- **Evidence:** Exact exit code 0; release artifacts unchanged.

### 2.5 Criterion: Full Workspace Tests

- **Criterion:** `cargo test --workspace --no-fail-fast` 0 failed, 1376 passed, 0 ignored (baseline).
- **Evidence:** Exact test count and outcome distribution.

### 2.6 Criterion: Relevant Cross-Platform Tests

- **Criterion:** Ubuntu, Windows and macOS test legs all pass `cargo test --workspace --no-fail-fast`.
- **Evidence:** Three-platform CI run (7/7 jobs SUCCESS) with per-leg test output.

---

## 3. SECURITY VALIDATION

### 3.1 Criterion: No New High Risks Introduced

- **Description:** Security risk register unchanged or updated with documented decisions; no new SR-C2 IDs elevated; test credentials in secrets only.
- **Evidence:** `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md` reviewed; no new high risks; test credentials verified in GitHub Actions secrets.
- **Threshold:** Zero new high risks; any risk changes documented with owner decision.

### 3.2 Criterion: Error Redaction Hardening

- **Description:** Credential-bearing URLs harden error redaction (keyword-line-based `security::redact` at `security.rs:286-318` ensures secrets redacted even without obvious keyword).
- **Evidence:** Security test suite (`security_tests.rs:85-103`) unchanged; redaction behaviour documented.
- **Threshold:** No regression in redaction; documented as accepted or improved.

---

## 4. DOCUMENTATION

### 4.1 Criterion: NDDB Documentation Updated

- **Criterion:** `docs/06-ndb.md:5` updated; status of PostgreSQL/MySQL/MariaDB based on integration-suite evidence.
- **Evidence:** File modification with exact change summary; cross-consistency with `specifications/language-conformance.md` and `specifications/backend-capability-matrix.md`.
- **Threshold:** Status line updated; no conflicting claims across docs.

### 4.2 Criterion: Database Config Documentation Extended

- **Criterion:** `docs/24-nxl-toml.md:158-170` extended with new `DatabaseConfig` fields (`connect_timeout`, `statement_timeout`, `idle_timeout`, `pool_size`, `tls` config; `DATABASE_URL` env-var override example).
- **Evidence:** File modification with exact change summary; consistent with `DatabaseConfig` code extension in `ndb.rs:89-174`.
- **Threshold:** Documentation complete; no stale claims.

---

## 5. CI EVIDENCE

### 5.1 Criterion: GitHub Actions Run Recorded

- **Criterion:** GitHub Actions run ID and conclusion recorded; per-job step conclusions visible; three-platform matrix green.
- **Evidence:** Run URL, job names, conclusions, attempt number, head SHA.
- **Expected format:** `Run ID: 515XXXX; Commit: d29f131; Attempt: 1; Conclusion: success; Jobs: build success, fmt success, test (ubuntu-latest) success, test (windows-latest) success, test (macos-latest) success, clippy success, dependency-audit success`.

### 5.2 Criterion: Three-Platform Matrix Green

- **Criterion:** Ubuntu, Windows and macOS test legs all pass.
- **Evidence:** Each platform leg's `cargo test --workspace --no-fail-fast` conclusion `success`; no skipped or cancelled legs.

---

## 6. NO PRODUCTION SOURCE CHANGE

### 6.1 Criterion: Only Allowlisted Paths Modified

- **Criterion:** Only `ci.yml`, `Cargo.toml` (dev-feature gate, behind feature flag), `ndb.rs`, new test file, and docs modified; no production source, dependency, lockfile, CI workflow (production jobs), or release file changed.
- **Evidence:** `git diff --name-only` restricted to allowed paths; `git status --porcelain` shows only allowed changes.
- **Threshold:** Zero modifications to production source, dependencies, lockfiles, CI workflow production jobs, or release files.

### 6.2 Criterion: Eight Initiation Reports Untouched

- **Criterion:** All eight preserved initiation reports remain untracked and unchanged.
- **Evidence:** `git ls-files --others --exclude-standard` lists exactly the seven untracked `PROGRAMME_C2_*.md` reports plus this report once written; `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` tracked in Phase 1 closure commit.
- **Threshold:** Zero changes to initiation reports.

---

## 7. DEFERRED ITEMS (Not Authorised in Phase 2)

The following acceptance criteria belong to Phase 3+ and are not authorised in Phase 2:

| # | Criterion | Phase | Dependence |
|---|---|---|---|
| **P2-B** | Pool hardening + concurrency verification (check-then-act race fix, health check/reset, pool wiring into `std::db`). | Phase 3+ | After P2-A evidence; can start on SQLite baseline. |
| **P2-C** | Production configuration, TLS, connection strings and timeouts (DatabaseConfig extension, DATABASE_URL, TLS config, db:fresh --seed fix, migration timestamp precision, migration lock). | Phase 3+ | Directly depends on P2-A server evidence; C2-01-T3 TLS decision separate. |
| **P2-D** | Query/identifier safety and driver-neutral transactions in `std.db` (quote_ident/allowlist, quote-aware SQL splitting, driver-neutral begin/commit/rollback, error redaction hardening). | Phase 3+ | Depends on P2-A server evidence for dialect-neutral proofs. |
| **P2-E** | Backup and restore implementation (nxlc db:backup/db:restore; SQLite online backup/pg_dump/mysqldump; checksums, retention, rotation, restore verification). | Phase 3+ | Depends on P2-A for server availability (pg_dump/mysqldump). |

**Phase 2 acceptance is limited to P2-A criteria only.** P2-B through P2-E are documented for future phases.

---

## 8. MANDATORY STOP CONDITION (Reiterated)

After submitting this report:

- **STOP.**
- Do not implement Phase 2.
- Do not start WS-01 or fix LC-024.
- Do not commit, push or publish any files.
- Submit the proposal for owner review.
- Wait for explicit written approval of the Phase 2 scope and implementation prompt.

**All seven acceptance criteria from §9 of `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` remain PASS from Phase 1.** Phase 2 acceptance criteria (above) are conditional on owner approval of P2-A scope.

**No source code was modified.** No tests were modified. No dependencies were changed. No Git operations were performed. All eight preserved initiation reports remain untouched. WS-01 was not implemented. LC-024 was not fixed. No later C2 phase was started.

---