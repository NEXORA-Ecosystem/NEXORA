# Programme B — Phase 3 Implementation Report

**Status:** COMPLETE — implementation and verification finished; awaiting separate owner decision  
**Task:** NEXORA Task Management API  
**Started / completed:** 2026-11-30  
**Repository:** `C:\xampp\htdocs\nxl`  
**Baseline HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c`  
**Final HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c` (unchanged)  
**Phase 2 acceptance:** recorded in `PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md` (approved with documented exceptions)  
**Phase 3 authorisation:** owner instruction of 2026-11-30 explicitly authorising execution of `PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md`  
**Stop gate:** Phase 3 is not self-accepted; Phase 4, release tagging and 1.0 readiness claims are out of scope.

---

## 1. Precondition and baseline

Verified before implementation:

| Check | Result |
|---|---|
| Phase 2 acceptance artefact exists | Yes — `PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md` |
| Separate written Phase 3 authorisation exists | Yes — owner instruction dated 2026-11-30 referencing the prepared prompt |
| `git rev-parse HEAD` at start | `2203d916c4874e8bda020d1e089ee4cbc3a9493c` |
| Staged changes at start | None (`git diff --cached --stat` empty) |
| Git mutations performed | None |
| Phase 1/2 work | Preserved unchanged and uncommitted |

Start `git status --short`:

```text
 M PRODUCTION_READINESS.md
 M compiler/src/handler.rs
 M compiler/src/lib.rs
 M compiler/src/vm.rs
 M compiler/src/web.rs
 M compiler/tests/phase_2_handler_tests.rs
?? PROGRAMME_B_PHASE_2_CLIPPY_BASELINE_COMPARISON_REPORT.md
?? PROGRAMME_B_PHASE_2_CLOSEOUT_REPORT.md
?? PROGRAMME_B_PHASE_2_FORMAL_ACCEPTANCE_CHECKLIST.md
?? PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md
?? PROGRAMME_B_PHASE_2_QUALITY_REMEDIATION_REPORT.md
?? PROGRAMME_B_PHASE_2_VERIFICATION_REPORT.md
?? PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md
```

The start status did not include Phase 3 files. The final status and diff stat are recorded in Section 10 and in
`PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`.

## 2. Chosen application path

The requested path `examples/task-management-api/` was available and was used. No closest-convention fallback was needed.
The project follows `examples/api/` for the manifest and handler layout, with a hand-authored migration following the NDB
convention in `examples/blog/`.

## 3. Files added or changed

### Added

- `examples/task-management-api/nxl.toml`
- `examples/task-management-api/src/main.nxl`
- `examples/task-management-api/README.md`
- `examples/task-management-api/database/migrations/0001_create_tasks.sql`
- `examples/task-management-api/handlers/create.nxl`
- `examples/task-management-api/handlers/list.nxl`
- `examples/task-management-api/handlers/get_one.nxl`
- `examples/task-management-api/handlers/update.nxl`
- `examples/task-management-api/handlers/delete.nxl`
- `compiler/tests/phase_3_task_api_tests.rs`
- `PROGRAMME_B_PHASE_3_IMPLEMENTATION_REPORT.md` — this report.
- `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`
- `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md` — pending owner decision.
- `PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md` — prepared but explicitly not authorised.

### Modified

- `PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md` — recorded the explicit authorisation; administrative only.
- `examples/README.md` — added the new example and corrected the stale `api` curl path from `/api/hello` to `/learners`.
- `PRODUCTION_READINESS.md` — minimal evidence-backed Phase 3 verification snapshot only.

No compiler, HTTP server, router, NDB driver, JSON, migration or CLI implementation code was changed. The only Rust test
change is the new integration-test target.

## 4. Work-package mapping

| Work package | Implementation | Evidence |
|---|---|---|
| P3.1 project setup/config/migrations | `nxl.toml` with `[package]`, `[web]`, `[database]` and five `[[route]]` entries; `0001_create_tasks.sql` creates `tasks` and `task_events` with `-- up` / `-- down` sections. | Verification report §4 and §5; clean `db:create`, `db:migrate`, `db:status`, repeat `db:migrate` transcript. |
| P3.2 task CRUD | Handlers `create.nxl`, `list.nxl`, `get_one.nxl`, `update.nxl`, `delete.nxl`. | Verification report §6; HTTP transcripts for 201/200/404 responses. |
| P3.3 NXL-authored JSON endpoints | All business logic is in NXL handlers using `std.nuf.json_body`, `std.nuf.json_response`, `std.nuf.error_response` and `std.nuf.with_header`. | Handler sources; verification report §6. |
| P3.4 route/query params | `/api/tasks/:id` reaches `request.params`; `status` and `limit` reach `request.query` and alter SQL/headers. | `X-Task-Id`, `X-Status-Filter` and filtered list transcripts; integration test assertions. |
| P3.5 parameterised DB/transactions | Every untrusted value is bound via variadic `?` parameters. Update/delete use `BEGIN IMMEDIATE`, `COMMIT` and `ROLLBACK` through existing `std.db.execute`; `task_events` audit rows are written in the same transaction. | Verification report §6 and §7; direct SQLite query showing `events: [(1, 'updated'), (2, 'deleted')]`, plus the injected-failure rollback test. |
| P3.6 validation/structured errors | Blank title, non-integer/out-of-range `limit`, invalid `status` and missing tasks return JSON `error` bodies. DB errors are caught and returned as a generic `500` JSON error without echoing driver messages. | Verification report §6; 400/404 transcript lines. |
| P3.7 status codes/headers | 201 create, 200 read/list/update/delete, 400 validation, 404 missing. JSON `content-type` plus `X-Task-Id` / `X-Status-Filter`; framework security/CORS headers retained. | Verification report §6 raw HTTP transcripts. |
| P3.8 HTTP/DB integration tests | `compiler/tests/phase_3_task_api_tests.rs` with five tests: CRUD/params/validation/headers, restart persistence, repeatable migration setup, injected-failure rollback, and invalid-ID handling. Uses real `nxlc serve`, ephemeral ports and raw HTTP. | Verification report §3 and §6; 5 passed, 0 failed. |
| P3.9 CLI execution/docs/demonstration | All setup, migration, serving and verification commands use the real `nxlc` binary; README documents commands, endpoints and conventions. | Verification report §4–§8; server stdout route list and `nuf:` access lines. |

## 5. Endpoint shape and rationale

| Operation | Endpoint | Handler |
|---|---|---|
| Create | `POST /api/tasks` | `handlers/create.nxl` |
| List | `GET /api/tasks?status=all&limit=20` | `handlers/list.nxl` |
| Retrieve | `GET /api/tasks/:id` | `handlers/get_one.nxl` |
| Update | `POST /api/tasks/:id/update` | `handlers/update.nxl` |
| Delete | `POST /api/tasks/:id/delete` | `handlers/delete.nxl` |

Rationale for deviations from the prompt's suggested shape:

1. The `/api/tasks` prefix is used because the owner explicitly required demonstration of `POST /api/tasks`,
   `GET /api/tasks`, `GET /api/tasks/:id`, `PUT /api/tasks/:id` and `DELETE /api/tasks/:id`. This report records the
   prefix adjustment.
2. The existing router accepts only `GET` and `POST` route methods; `PUT`, `PATCH` and `DELETE` are rejected by
   `compiler/src/web.rs`. Changing the router would be a framework change requiring a separate stop-for-approval gate.
   Update/delete are therefore implemented as `POST` action endpoints. This keeps the work inside the authorised
   application scope.
3. NDB returns every cell as a string. Task ids, `completed` values and timestamps therefore appear as JSON strings;
   this matches the existing `examples/api` behaviour and avoids mixed-type NXL map literals.
4. NXL has no transaction builtin, so transactions are expressed with explicit SQL transaction statements through the
   existing `std.db.execute` builtin. No new language feature was introduced.

## 6. Errors and risk handling

- Validation and missing-record responses are authored in NXL with explicit statuses and JSON `error` bodies.
- Unexpected handler/DB faults are caught where possible and converted to a generic `500 {"error":"database error"}`.
  Raw database messages are not returned to clients.
- The Phase 2 risks remain registered and unchanged: DB errors inside handlers, symlink-style handler path escape,
  cache bounding/eviction, handler timeout/cancellation, and JS/Rust backend parity. This implementation demonstrates a
  structured DB-error path but does not close the risk register.
- Clippy remains red on the accepted 294-error backlog. Phase 3 introduced no new Clippy finding.

## 7. Verification summary

Full details, raw lines and transcripts are in `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`.

| Gate | Result |
|---|---|
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | exit 0 |
| `cargo +stable-x86_64-pc-windows-msvc test --test phase_3_task_api_tests -- --test-threads=1 --nocapture` | exit 0; 5 passed, 0 failed, 0 ignored, 0 filtered |
| `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | exit 0; 52 result blocks, 1,319 passed, 0 failed, 0 ignored, 0 filtered |
| `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | exit 101; 294 pre-existing findings; CI still red |

## 8. Corrections made during implementation

- An early `nxlc check` pass showed that `return` across a `try` boundary is unsupported (`NXL2007`). All handlers were
  restructured to assign a response variable and keep the single `return` outside every `try`; the final five explicit
  handler checks exit 0.
- The first restart-test helper assumed the literal default port `8080` and failed when applied twice to the same temp
  project. It was made idempotent by rewriting any `port = ...` line; the final target passes 5/5.
- The first manual transcript helper ran CLI commands from the repository root and stripped JSON quotes before `curl`.
  It was corrected to use an explicit working directory and JSON body files; the final transcript is complete and all
  commands exited 0.
- After owner authorisation, the two identified evidence gaps were closed with narrowly scoped tests only:
  `failed_update_rolls_back_without_partial_changes` injects a controlled SQLite trigger failure after `BEGIN IMMEDIATE`
  and verifies a generic 500, no partial task change, no committed audit row and later database usability;
  `invalid_ids_produce_structured_client_errors` covers non-numeric, zero, negative and oversized IDs on retrieve,
  update and delete, plus the empty-segment route. No handler or framework change was required.

These were implementation-harness corrections and evidence additions only; no framework code was changed.

## 9. Stop-for-approval gate

Implementation and verification are complete. This report does **not** accept Phase 3, declare production readiness,
claim a release, or begin Phase 4. A separate owner decision is required before any further programme phase.

## 10. Final Git evidence

Final `git rev-parse HEAD`:

```text
2203d916c4874e8bda020d1e089ee4cbc3a9493c
```

Final `git status --short`:

```text
 M PRODUCTION_READINESS.md
 M compiler/src/handler.rs
 M compiler/src/lib.rs
 M compiler/src/vm.rs
 M compiler/src/web.rs
 M compiler/tests/phase_2_handler_tests.rs
 M examples/README.md
?? PROGRAMME_B_PHASE_2_CLIPPY_BASELINE_COMPARISON_REPORT.md
?? PROGRAMME_B_PHASE_2_CLOSEOUT_REPORT.md
?? PROGRAMME_B_PHASE_2_FORMAL_ACCEPTANCE_CHECKLIST.md
?? PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md
?? PROGRAMME_B_PHASE_2_QUALITY_REMEDIATION_REPORT.md
?? PROGRAMME_B_PHASE_2_VERIFICATION_REPORT.md
?? PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md
?? PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md
?? PROGRAMME_B_PHASE_3_IMPLEMENTATION_REPORT.md
?? PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md
?? PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md
?? compiler/tests/phase_3_task_api_tests.rs
?? examples/task-management-api/
```

Final `git diff --stat`:

```text
 PRODUCTION_READINESS.md                 | 178 ++++++++++++++++++++++++++++++--
 compiler/src/handler.rs                 |  12 +--
 compiler/src/lib.rs                     |   2 +-
 compiler/src/vm.rs                      |  34 +++----
 compiler/src/web.rs                     |  15 ++-
 compiler/tests/phase_2_handler_tests.rs |  16 ++-
 examples/README.md                      |  13 ++-
 7 files changed, 217 insertions(+), 53 deletions(-)
```

Final `git diff --cached --stat` was empty. No commit, stage, tag, push, pull, merge, branch, reset, rebase or other Git
mutation was performed at any point.
