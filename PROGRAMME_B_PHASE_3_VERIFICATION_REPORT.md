# Programme B — Phase 3 Verification Report

**Status:** VERIFICATION COMPLETE — not an acceptance decision  
**Date:** 2026-11-30  
**Repository:** `C:\xampp\htdocs\nxl`  
**Baseline / final HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c` (unchanged)  
**Implementation report:** `PROGRAMME_B_PHASE_3_IMPLEMENTATION_REPORT.md`  
**Stop gate:** Phase 4, release tagging and production/1.0 readiness claims remain unauthorised.

This report records verification evidence only. It does not accept Phase 3, close the Phase 2 risk register, or declare
CI green.

---

## 1. Environment and toolchain

All Rust commands were run from `C:\xampp\htdocs\nxl\compiler` after initialising the MSVC host environment with:

```text
C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat
```

Exact versions recorded during the formatting gate:

```text
rustc 1.100.0 (0ef1bc386 2026-11-09)
binary: rustc
commit-hash: 0ef1bc386059596dada8fb65b50425aab2ea637a
commit-date: 2026-11-09
host: x86_64-pc-windows-msvc
release: 1.100.0
LLVM version: 23.1.5
cargo 1.100.0 (3acc79c0c 2026-11-05)
```

## 2. Command and exit-code summary

| Gate | Command (run from `compiler/`) | Exit | Result |
|---|---|---:|---|
| Formatting | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | 0 | Clean |
| Handler syntax | `cargo +stable-x86_64-pc-windows-msvc run --quiet --manifest-path C:\xampp\htdocs\nxl\compiler\Cargo.toml -- check <handler>` for each of the five handlers | 0 each | All five handlers compile |
| Phase 3 integration | `cargo +stable-x86_64-pc-windows-msvc test --test phase_3_task_api_tests -- --test-threads=1 --nocapture` | 0 | 5 passed, 0 failed, 0 ignored, 0 filtered |
| Full workspace | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1` | 0 | 52 result blocks, 1,319 passed, 0 failed, 0 ignored, 0 filtered |
| Clippy | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | 101 | 294 pre-existing findings; CI remains red |

## 3. Formatting

Final raw output after rustfmt normalisation of the new Phase 3 test file:

```text
**********************************************************************
** Visual Studio 2026 Developer Command Prompt v18.12.1
** Copyright (c) 2026 Microsoft Corporation
**********************************************************************
[vcvarsall.bat] Environment initialized for: 'x64'
FMT_EXIT=0
```

The first check reported formatting differences only in `compiler/tests/phase_3_task_api_tests.rs`; the workspace
formatter was run and the final check exited 0. No unrelated source or test logic changed.

## 4. NXL handler checks

Each command was run from `C:\xampp\htdocs\nxl\examples\task-management-api` with the project manifest present:

```text
cargo +stable-x86_64-pc-windows-msvc run --quiet --manifest-path C:\xampp\htdocs\nxl\compiler\Cargo.toml -- check handlers/create.nxl
cargo +stable-x86_64-pc-windows-msvc run --quiet --manifest-path C:\xampp\htdocs\nxl\compiler\Cargo.toml -- check handlers/list.nxl
cargo +stable-x86_64-pc-windows-msvc run --quiet --manifest-path C:\xampp\htdocs\nxl\compiler\Cargo.toml -- check handlers/get_one.nxl
cargo +stable-x86_64-pc-windows-msvc run --quiet --manifest-path C:\xampp\htdocs\nxl\compiler\Cargo.toml -- check handlers/update.nxl
cargo +stable-x86_64-pc-windows-msvc run --quiet --manifest-path C:\xampp\htdocs\nxl\compiler\Cargo.toml -- check handlers/delete.nxl
```

Final raw lines:

```text
HANDLER_CHECK_EXIT=0
ok: C:\xampp\htdocs\nxl\examples\task-management-api\handlers\create.nxl
ok: C:\xampp\htdocs\nxl\examples\task-management-api\handlers\list.nxl
ok: C:\xampp\htdocs\nxl\examples\task-management-api\handlers\get_one.nxl
ok: C:\xampp\htdocs\nxl\examples\task-management-api\handlers\update.nxl
ok: C:\xampp\htdocs\nxl\examples\task-management-api\handlers\delete.nxl
```

An earlier check failed with `error[NXL2007]: return across a try boundary is not supported yet; assign the result to a
variable and return after the try block`. All handlers were restructured accordingly; the final result is above.

## 5. Clean project setup and migrations

Executed with the real `nxlc` binary against a fresh copy of `examples/task-management-api` in
`C:\Users\mirro\AppData\Local\Temp\opencode\p3_http_demo`.

Raw CLI transcript:

```text
## Clean setup: create database
command: nxlc db:create
Created database at C:\Users\mirro\AppData\Local\Temp\opencode\p3_http_demo\database/tasks.sqlite
exit_code: 0

## Clean setup: apply migration
command: nxlc db:migrate
migrated 1 migration(s):
  0001_create_tasks.sql
exit_code: 0

## Clean setup: migration status
command: nxlc db:status
migration                                batch
0001_create_tasks.sql                    applied in batch 1
exit_code: 0

## Repeat migration: idempotence
command: nxlc db:migrate
nothing to migrate
exit_code: 0
```

A separate migration probe also confirmed `DB_FILE=True` for `database/tasks.sqlite`.

## 6. Phase 3 integration tests

Command:

```text
cargo +stable-x86_64-pc-windows-msvc test --test phase_3_task_api_tests -- --test-threads=1 --nocapture
```

Final raw result lines from `C:\Users\mirro\AppData\Local\Temp\opencode\p3_integration_tests.log`:

```text
running 5 tests
test crud_query_parameters_validation_and_headers_over_real_http ... ok
test failed_update_rolls_back_without_partial_changes ... ok
test invalid_ids_produce_structured_client_errors ... ok
test migrations_are_repeatable_from_clean_project_setup ... ok
test records_persist_across_cli_server_restarts ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.37s
```

Command exit code: `0`.

The target starts the real `nxlc serve` process on an ephemeral port, uses raw HTTP/1.1 over `TcpStream`, and kills/waits
for each server. The original three tests cover CRUD, route/query parameters, headers, validation, migration repeatability
and persistence after restarts. Two narrowly scoped evidence-completion tests were added under explicit owner
authorisation:

- `failed_update_rolls_back_without_partial_changes` creates a task, installs a temporary SQLite trigger that aborts the
  `task_events` insert during an update, and verifies that the response is `500` with `{"error":"database error"}`.
  It then reads the task back and confirms the original description and `completed:"0"` remain, confirms no `updated`
  audit row was committed for that task, removes the trigger, performs a successful update and confirms exactly one audit
  row is committed afterwards. A final list request confirms the database remains usable.
- `invalid_ids_produce_structured_client_errors` creates a valid control task, then exercises `not-a-number`, `0`, `-1`
  and `9223372036854775808` on `GET /api/tasks/:id`, `POST /api/tasks/:id/update` and `POST /api/tasks/:id/delete`.
  Every case returns `404` with `{"error":"no such task"}`; the control task remains readable. The empty trailing segment
  returns the framework's HTML `404`, with no internal-server error.

No handler or framework change was needed to close either gap.

An earlier run failed only because the restart helper's port rewrite expected the literal `8080` and could not be applied
twice. The helper was made idempotent; the final run above passes 5/5.

## 7. Full workspace tests

Command:

```text
cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast -- --test-threads=1
```

Final raw excerpt from `C:\Users\mirro\AppData\Local\Temp\opencode\p3_full_workspace.log`:

```text
     Running tests\p6_rust_tests.rs
running 6 tests
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.28s

     Running tests\phase_2_handler_tests.rs
running 19 tests
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.19s

     Running tests\phase_3_task_api_tests.rs
running 5 tests
test crud_query_parameters_validation_and_headers_over_real_http ... ok
test failed_update_rolls_back_without_partial_changes ... ok
test invalid_ids_produce_structured_client_errors ... ok
test migrations_are_repeatable_from_clean_project_setup ... ok
test records_persist_across_cli_server_restarts ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.30s

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Command exit code: `0`.

Computed from all 52 `test result:` blocks in the raw log:

```text
result_lines=52
passed=1319
failed=0
ignored=0
measured=0
filtered=0
running_lines=52
running_sum=1319
```

Test threads were serialized because `p6_rust_tests` stalls when two tests concurrently spawn `rustc` on this host.
All 52 blocks ran; the final `running 0 tests` block is the doc-test target, not a skipped test. No test was ignored,
measured separately or filtered out.

## 8. Clippy

Command:

```text
cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings
```

Final raw tail:

```text
error: could not compile `nxl-compiler` (lib test) due to 294 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `nxl-compiler` (lib) due to 294 previous errors
CLIPPY_EXIT=101
```

Finding count and Phase 3 attribution:

```text
C:\Users\mirro\AppData\Local\Temp\opencode\baseline_clippy.log findings=294 phase3_refs=0
C:\Users\mirro\AppData\Local\Temp\opencode\remediation_clippy.log findings=294 phase3_refs=0
C:\Users\mirro\AppData\Local\Temp\opencode\p3_clippy.log findings=294 phase3_refs=0
```

The two additional lines reported by a naive `^error:` count are crate-level summaries, not findings. The 294 findings
are identical to the accepted pre-existing backlog; no Clippy finding references `phase_3_task_api_tests.rs` or
`examples/task-management-api/`. This log was regenerated after the two evidence-completion tests were added, so the
zero Phase 3 attribution covers the final test file. CI remains red. This does not waive the backlog.

## 9. Final Git evidence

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

Final `git diff --cached --stat` was empty, confirming nothing was staged.

No commit, stage, tag, push, pull, merge, branch, reset, rebase, squash or other Git mutation was performed. The Phase 1
and Phase 2 changes remain uncommitted and preserved.

## 10. HTTP request/response transcripts

The complete transcript is at `C:\Users\mirro\AppData\Local\Temp\opencode\p3_http_transcript.log`. The blocks below are
verbatim selected lines from that transcript; middleware CORS/security headers are omitted in some blocks for brevity.

### Create — `POST /api/tasks`

```text
HTTP/1.1 201 Created
content-type: application/json; charset=utf-8
x-task-id: 1
access-control-allow-origin: *
x-content-type-options: nosniff
referrer-policy: strict-origin-when-cross-origin
x-frame-options: DENY
content-length: 74

{"id":"1","title":"Write Phase 3 report","description":"Capture evidence"}
exit_code: 0
```

Second create returned `201`, `x-task-id: 2` and `{"id":"2","title":"Review evidence","description":"Second task"}`.

### List — `GET /api/tasks`

```text
HTTP/1.1 200 OK
content-type: application/json; charset=utf-8
x-status-filter: all
access-control-allow-origin: *
x-content-type-options: nosniff
referrer-policy: strict-origin-when-cross-origin
x-frame-options: DENY

{"tasks":[{"completed":"0","created_at":"2026-11-30 05:13:24","description":"Capture evidence","id":"1","title":"Write Phase 3 report","updated_at":"2026-11-30 05:13:24"},{"completed":"1","created_at":"2026-11-30 05:13:24","description":"Second task","id":"2","title":"Review evidence","updated_at":"2026-11-30 05:13:24"}]}
exit_code: 0
```

### Query parameters — `GET /api/tasks?status=open&limit=1`

```text
HTTP/1.1 200 OK
content-type: application/json; charset=utf-8
x-status-filter: open
access-control-allow-origin: *
x-content-type-options: nosniff
referrer-policy: strict-origin-when-cross-origin
x-frame-options: DENY

{"tasks":[{"completed":"0","created_at":"2026-11-30 05:13:24","description":"Capture evidence","id":"1","title":"Write Phase 3 report","updated_at":"2026-11-30 05:13:24"}]}
exit_code: 0
```

`GET /api/tasks?status=done` returned `200`, `x-status-filter: done` and only task id `2` with `"completed":"1"`.

### Route parameter — `GET /api/tasks/1`

```text
HTTP/1.1 200 OK
content-type: application/json; charset=utf-8
x-task-id: 1
access-control-allow-origin: *
x-content-type-options: nosniff
referrer-policy: strict-origin-when-cross-origin
x-frame-options: DENY

{"completed":"0","created_at":"2026-11-30 05:13:24","description":"Capture evidence","id":"1","title":"Write Phase 3 report","updated_at":"2026-11-30 05:13:24"}
exit_code: 0
```

### Update — `POST /api/tasks/1/update`

```text
HTTP/1.1 200 OK
content-type: application/json; charset=utf-8
x-task-id: 1
access-control-allow-origin: *
x-content-type-options: nosniff
referrer-policy: strict-origin-when-cross-origin
x-frame-options: DENY

{"updated":"1"}
exit_code: 0
```

Verification read-back returned `200` with `"description":"Evidence captured"`, `"completed":"1"` and
`"updated_at":"2026-11-30 05:13:25"`.

### Delete — `POST /api/tasks/2/delete`

```text
HTTP/1.1 200 OK
content-type: application/json; charset=utf-8
x-task-id: 2
access-control-allow-origin: *
x-content-type-options: nosniff
referrer-policy: strict-origin-when-cross-origin
x-frame-options: DENY

{"deleted":"2"}
exit_code: 0
```

### Missing record — `GET /api/tasks/2`

```text
HTTP/1.1 404 Not Found
content-type: application/json; charset=utf-8
access-control-allow-origin: *
x-content-type-options: nosniff
referrer-policy: strict-origin-when-cross-origin
x-frame-options: DENY

{"error":"no such task"}
exit_code: 0
```

### Validation errors

```text
HTTP/1.1 400 Bad Request
content-type: application/json; charset=utf-8

{"error":"title is required"}
exit_code: 0

HTTP/1.1 400 Bad Request
content-type: application/json; charset=utf-8

{"error":"limit must be an integer"}
exit_code: 0

HTTP/1.1 400 Bad Request
content-type: application/json; charset=utf-8

{"error":"status must be all, open or done"}
exit_code: 0
```

### Persistence after server restart — `GET /api/tasks/1`

The first server was killed and a second `nxlc serve` process was started on a new port against the same project:

```text
restart_port: 60952
HTTP/1.1 200 OK
content-type: application/json; charset=utf-8
x-task-id: 1

{"completed":"1","created_at":"2026-11-30 05:13:24","description":"Evidence captured","id":"1","title":"Write Phase 3 report","updated_at":"2026-11-30 05:13:25"}
exit_code: 0

command: nxlc db:status
migration                                batch
0001_create_tasks.sql                    applied in batch 1
exit_code: 0
```

## 11. Database and transaction evidence

Direct SQLite query before the restart:

```text
tasks: [(1, 'Write Phase 3 report', 'Evidence captured', 1)]
events: [(1, 'updated'), (2, 'deleted')]
exit_code: 0
```

This confirms:

- The updated task persisted in `tasks`.
- The deleted task was absent from `tasks`.
- Both transactional actions wrote their `task_events` audit rows in the same SQLite file.
- The task survived a full server process restart and a separate `nxlc db:status` invocation.

## 12. CLI execution evidence

Server stdout from the real `nxlc serve` process:

```text
NUF server listening on http://127.0.0.1:60936 (development)
  POST /api/tasks
  GET /api/tasks
  GET /api/tasks/{id}
  POST /api/tasks/{id}/update
  POST /api/tasks/{id}/delete
  GET /openapi.json
  GET /openapi.json
  press Ctrl+C to stop
```

Access log from the first server:

```text
nuf: POST /api/tasks 201
nuf: POST /api/tasks 201
nuf: GET /api/tasks 200
nuf: GET /api/tasks 200
nuf: GET /api/tasks 200
nuf: GET /api/tasks/1 200
nuf: POST /api/tasks/1/update 200
nuf: GET /api/tasks/1 200
nuf: POST /api/tasks/2/delete 200
nuf: GET /api/tasks/2 404
nuf: POST /api/tasks 400
nuf: GET /api/tasks 400
nuf: GET /api/tasks 400
```

Second server access log:

```text
nuf: GET /api/tasks/1 200
```

No bespoke test-only launcher was used for the demonstration; setup, migrations, serving and status checks all used
`nxlc`.

## 13. Acceptance-criterion mapping

| Criterion | Evidence |
|---|---|
| Clean project setup succeeds from documented instructions | §5 raw `db:create`/`db:migrate`/`db:status`; `examples/task-management-api/README.md`. |
| Migration succeeds and is repeatable | §5 `migrated 1 migration(s)` then `nothing to migrate`; §6 `migrations_are_repeatable_from_clean_project_setup` passes. |
| CRUD works through real HTTP against a real configured database | §6 real `nxlc serve` target; §10 create/list/get/update/delete transcripts; §11 SQLite query. |
| JSON request and response shapes are valid and consistent | §10 JSON bodies and `content-type: application/json; charset=utf-8` on every application response. |
| Route and query parameters reach NXL handlers and affect behaviour | §10 `x-task-id` for `:id`; `x-status-filter` and filtered bodies for `status`/`limit`. |
| Validation failures produce structured errors and correct statuses | §10 three `400` responses with JSON `error` bodies; §6 assertions. |
| Response headers and content types are correct | §10 `content-type`, `X-Task-Id`, `X-Status-Filter` and framework CORS/security headers. |
| Records persist across process/CLI restarts | §10 restart read-back `200`; §11 direct SQLite state; §12 second server access log. |
| A controlled failure after `BEGIN IMMEDIATE` rolls back without partial changes | §6 `failed_update_rolls_back_without_partial_changes` passes: generic 500, unchanged task, no committed audit row, successful recovery and usable database. |
| Invalid and out-of-range IDs produce predictable structured client errors | §6 `invalid_ids_produce_structured_client_errors` passes: non-numeric, zero, negative and oversized IDs return `404 {"error":"no such task"}` on retrieve/update/delete; empty segment is a framework HTML 404. |
| Automated HTTP and database integration tests pass and are repeatable | §6 5/5 pass; §7 full workspace 1,319 pass with the Phase 3 target included. |
| No Git mutation, release declaration or Phase 4 work | §9 and implementation report §9. |

## 14. Readiness update and outstanding items

`PRODUCTION_READINESS.md` was updated with a minimal evidence-backed Phase 3 verification snapshot. It does not change
the verdict: the compiler is not ready for an NXL 1.0 release candidate. Outstanding items remain the full type system,
native backends, complete NIR semantics, production runtime, hosted registry, red Clippy gate, Phase 2 untested handler
cases, and broader NUI adapters. The Phase 2 risk register remains open and unchanged.

The two evidence gaps raised for owner review — rollback failure injection and invalid-ID handling — are closed by the
additional tests recorded in §6. Closing those gaps does not accept Phase 3, close the Phase 2 risk register, or change
the release stop gate.

Phase 3 is **not accepted** by this report. A separate owner decision is required before Phase 4.

## 15. Evidence artefacts

Repository artefacts:

- `PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md` — authorisation record.
- `PROGRAMME_B_PHASE_3_IMPLEMENTATION_REPORT.md`
- `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`
- `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md` — pending owner decision; not an acceptance record.
- `examples/task-management-api/` and `examples/README.md`
- `compiler/tests/phase_3_task_api_tests.rs`
- `PRODUCTION_READINESS.md`

External raw logs retained on this host:

- `C:\Users\mirro\AppData\Local\Temp\opencode\p3_fmt_check.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\p3_evidence_fmt.log` — formatting rerun after the evidence additions.
- `C:\Users\mirro\AppData\Local\Temp\opencode\p3_handler_check.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\p3_integration_tests.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\p3_full_workspace.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\p3_clippy.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\p3_http_transcript.log`
- `C:\Users\mirro\AppData\Local\Temp\opencode\p3_migration_probe.log`
## 8. P4R.4 evidence addendum (2026-12-06)

Under the existing P4R.4 authorization, the Phase 3 Task API integration test was extended (evidence only; no handler/framework feature change) to cover previously noted gaps:
- malformed JSON body on `POST /api/tasks` -> structured `400` with `{"error":"invalid request body"}`
- malformed JSON body on `POST /api/tasks/:id/update` -> structured `400` with `{"error":"invalid request body"}`
- `limit=0`, `limit=101`, `limit=-1` on `GET /api/tasks` -> structured `400` responses with existing validation messages

Command:
```text
cargo +stable-x86_64-pc-windows-msvc test --test phase_3_task_api_tests -- --test-threads=1
```
Exit: `0`

Raw result:
```text
running 5 tests
test crud_query_parameters_validation_and_headers_over_real_http ... ok
test failed_update_rolls_back_without_partial_changes ... ok
test invalid_ids_produce_structured_client_errors ... ok
test migrations_are_repeatable_from_clean_project_setup ... ok
test records_persist_across_cli_server_restarts ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.60s
```

This addendum does not change the recorded Phase 3 decision state, does not sign the acceptance checklist, and does not authorize Phase 4/closure/readiness.
