# Programme B — Phase 3 Formal Acceptance Checklist

**Status:** DECISION RECORDED — PENDING OWNER SIGNATURE  
**Prepared:** 2026-11-30  
**Subject:** NEXORA Task Management API implementation and verification  
**Baseline / final HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c`  
**Repository protection:** no Git mutation performed; no staged changes; no release tag or production-readiness claim  
**Phase 4:** not started and not authorised by this document

> This is a review and decision artefact only. The decision **Accept with documented exceptions** has been recorded by
> written instruction, but formal execution is pending owner name, signature and date. This document does not waive any
> risk, authorise Phase 4, or certify production readiness. Those owner-controlled fields remain blank.

---

## 1. Owner guidance received

The following guidance was received on 2026-11-30 and is recorded here as review direction, **not** as an acceptance
decision:

- Proceed to the **Phase 3 Formal Review and Owner Acceptance Gate**, not Phase 4 yet.
- Phase 3 implementation and verification have been reported complete.
- Acceptance should follow review of the implementation report, verification report, integration tests and live
  CLI/HTTP transcript.
- Native `PUT`, `PATCH` and `DELETE` routing should be recorded as a future NUF framework enhancement rather than
  disguising the GET/POST-only router limitation.
- The unchanged 294-error Clippy backlog is a documented Phase 2 exception, not a Phase 3 quality waiver; CI remains
  red.
- The next formal document should be this checklist, and it must not authorise Phase 4 automatically.
- After the two database-correctness gaps were identified, the owner explicitly authorised a narrowly scoped
  evidence-completion task: add the failure-injection and invalid-ID tests, rerun the relevant target and full
  workspace suite, and update the Phase 3 reports/checklist.
- The owner described this as evidence completion, not a new feature programme. It does not change the pending
  acceptance decision.
- A subsequent written instruction recorded the decision **Accept with documented exceptions**, with the exceptions
  listed in §6 and the owner name, signature and date intentionally left for the owner to complete. That instruction
  explicitly stated that the recommendation itself is not the owner's signature or approval.

## 2. Evidence reviewed

Documentary review of the following artefacts was performed:

| Artefact | Purpose |
|---|---|
| `PROGRAMME_B_PHASE_3_IMPLEMENTATION_REPORT.md` | Scope, work-package mapping, endpoint rationale, deviations and stop gate |
| `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md` | Commands, exit codes, raw gate lines, HTTP transcripts, DB evidence and acceptance mapping |
| `compiler/tests/phase_3_task_api_tests.rs` | Five automated integration tests using real `nxlc serve`, ephemeral ports and raw HTTP |
| `C:\Users\mirro\AppData\Local\Temp\opencode\p3_integration_tests.log` | Raw final result for the five-test Phase 3 target |
| `C:\Users\mirro\AppData\Local\Temp\opencode\p3_http_transcript.log` | Live CLI/HTTP transcript retained on this host |
| `PRODUCTION_READINESS.md` | Minimal evidence-backed Phase 3 verification snapshot |
| `examples/task-management-api/` | Example manifest, handlers, migration and README |

This checklist records a documentary review of those artefacts. It does not repeat the gates, perform an independent
security audit, or expand the evidence beyond what was supplied.

## 3. Reported gate position

| Area | Reported result | Review note |
|---|---|---|
| Five NXL API handlers | Delivered | All five explicit `nxlc check` invocations reported exit 0 |
| SQLite migration | Delivered | `db:create`, `db:migrate`, `db:status`, repeat `db:migrate` evidenced |
| Parameterised NDB queries | Delivered | Variadic `?` bindings used; no request concatenation recorded |
| SQL transactions | Delivered in handlers | Commit path, audit rows and injected-failure rollback now evidenced |
| Route and query parameters | Delivered | `X-Task-Id` and `X-Status-Filter` headers plus filtered bodies evidenced |
| Validation and JSON errors | Delivered | 400/404 JSON error bodies evidenced |
| CLI setup and serving | Verified | Real `nxlc` process used; route list and access log recorded |
| Phase 3 integration tests | 5 passed | Two evidence-completion tests added; remaining edge limits noted in §4.4 |
| Full workspace | 1,319 passed, 0 failed | 52 result blocks, 0 ignored, 0 filtered; serialized test threads |
| Formatting | Passed | Final `fmt --all -- --check` exit 0 |
| Clippy | 294 existing findings, no Phase 3 references | CI remains red; not waived by this checklist |
| Git protection | Maintained | HEAD unchanged; no commit/stage/tag/push/branch/history rewrite |

## 4. Five required review areas

### 4.1 CRUD correctness

**Outcome: evidenced.**

Supported by evidence:

- `POST /api/tasks` returned `201` with `{"id":"1",...}` and `X-Task-Id: 1`.
- `GET /api/tasks` returned `200` with both created tasks.
- `GET /api/tasks/1` returned `200` with `X-Task-Id: 1`.
- `POST /api/tasks/1/update` returned `200` and read-back showed the updated description and `completed:"1"`.
- `POST /api/tasks/2/delete` returned `200`; subsequent `GET /api/tasks/2` returned `404` with
  `{"error":"no such task"}`.
- Integration test `crud_query_parameters_validation_and_headers_over_real_http` asserts the same flow.

Evidence added for the former gap:

- A missing numeric ID is evidenced by the deleted task `GET /api/tasks/2` returning `404`.
- The new `invalid_ids_produce_structured_client_errors` test covers `not-a-number`, `0`, `-1` and
  `9223372036854775808` on retrieve, update and delete. Every case returns `404` with
  `{"error":"no such task"}`; no case returns an internal-server error or accidentally matches the control task.
- An empty trailing segment (`/api/tasks/`) returns the framework's HTML `404` rather than an application JSON body.
  This is a route-level response, not a database error.

### 4.2 Database integrity

**Outcome: persistence, audit rows and rollback-on-failure evidenced.**

Supported by evidence:

- Direct SQLite query after the HTTP flow showed:
  `tasks: [(1, 'Write Phase 3 report', 'Evidence captured', 1)]`.
- `task_events` contained `(1, 'updated')` and `(2, 'deleted')`, showing both transactional actions were recorded.
- The task survived a full `nxlc serve` restart on a new port and a separate `nxlc db:status` invocation.
- Migration status remained `applied in batch 1`.
- Integration test `records_persist_across_cli_server_restarts` verifies restart persistence.

Evidence added for the former gap:

- The new `failed_update_rolls_back_without_partial_changes` test installs a temporary SQLite trigger that aborts the
  `task_events` insert during an update. The API returns `500 {"error":"database error"}`.
- Read-back confirms no partial task change: the original description remains and `completed` stays `"0"`.
- A direct count confirms no `updated` audit row was committed for that task.
- After the trigger is removed, a retry succeeds, commits exactly one audit row, and a list request confirms the database
  remains usable.
- The invalid-ID test also exercises update and delete with malformed IDs, both returning structured `404` responses.

### 4.3 API correctness

**Outcome: evidenced.**

- Validation failures returned `400` with structured JSON bodies:
  `title is required`, `limit must be an integer`, `status must be all, open or done`.
- Missing task returned `404` with `{"error":"no such task"}`.
- `content-type: application/json; charset=utf-8` was present on application responses.
- `X-Task-Id` was present on create, retrieve, update and delete responses.
- `X-Status-Filter` reflected `all`, `open` and `done` query values and the response bodies matched the filters.
- `limit=1` affected the number of returned rows.
- Framework CORS/security middleware headers were retained.

### 4.4 Testing completeness

**Outcome: both owner-identified gaps closed; some edge coverage remains limited.**

- Five integration tests passed and are repeatable from a clean project setup.
- The live transcript covers both filters, validation errors, direct SQLite verification and a server restart.
- The two new tests close the previously recorded gaps: transaction rollback under controlled failure and invalid-ID
  behaviour.
- Remaining limits / evidence notes (P4R.4 update):
  - Malformed JSON bodies are now covered by `phase_3_task_api_tests` (`POST /api/tasks` and `POST /api/tasks/:id/update` return structured `400 invalid request body` responses).
  - `limit` boundary cases are now covered (`limit=0`, `limit=101`, `limit=-1` return structured `400` responses with existing messages).
  - No native `PUT`/`PATCH`/`DELETE` method test, by design (router remains GET/POST-only; this is a documented limitation, not evidence of support).

The owner should decide whether the remaining limits are acceptable for Phase 3 acceptance. This update adds evidence only; it does not change the recorded decision state or sign/close acceptance.

### 4.5 Framework limitations and outstanding risks

**Outcome: documented, not resolved.**

| Item | Status | Disposition |
|---|---|---|
| Router accepts only `GET` and `POST` | Documented | Update/delete use POST action endpoints; native `PUT`/`PATCH`/`DELETE` routing is a future NUF enhancement |
| 294 Clippy findings | Open | Documented Phase 2 exception only; CI remains red; not waived by Phase 3 |
| DB errors inside handlers | Open risk | Structured generic 500 path demonstrated; risk register not closed |
| Symlink-style handler path escape | Open risk | Unchanged from Phase 2 |
| Cache bounding/eviction | Open risk | Unchanged from Phase 2 |
| Handler timeout/cancellation | Open risk | Unchanged from Phase 2 |
| JS/Rust backend parity | Open risk | Unchanged from Phase 2 |
| Non-numeric/invalid ID handling | Evidence added | Structured 404s now tested; not a new feature or framework change |
| Transaction rollback on injected failure | Evidence added | Controlled abort now tested; risk register remains unchanged |

## 5. Recommended decision options

The following options were presented for owner selection. Option 2 has been recorded by written instruction; the owner
signature and date are still pending.

1. **Accept Phase 3** — if the remaining edge limits are judged non-blocking.
2. **Accept Phase 3 with documented exceptions** — recording the GET/POST-only router limitation, Clippy backlog,
   Phase 2 risks and any remaining API edge limits the owner chooses to note.
3. **Defer acceptance** — request additional evidence for malformed JSON bodies, limit boundaries and/or expanded API
   edge coverage before deciding.
4. **Reject / return for remediation** — require changes before another acceptance review.

Any acceptance of Phase 3 does **not** authorise Phase 4. Phase 4 requires a separate written decision referencing
`PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md`.

## 6. Owner decision block

**Decision (select one):**

- [ ] Accept
- [x] Accept with documented exceptions
- [ ] Defer pending additional evidence
- [ ] Reject / return for remediation

**Exceptions accepted (if any):**

1. The 294-error Clippy backlog remains open; the CI Clippy gate is failing and remains a documented Phase 2
   exception, not a Phase 3 quality waiver.
2. Native `PUT`/`PATCH`/`DELETE` routing remains a future NUF framework enhancement; Phase 3 uses
   `POST /api/tasks/:id/update` and `POST /api/tasks/:id/delete`.
3. Previously identified Phase 2 security risks remain open: DB errors inside handlers, symlink-style handler path
   escape, cache bounding/eviction, handler timeout/cancellation, and JS/Rust backend parity.
4. This decision does not certify Production Release 1.0 or general production readiness.
5. Phase 4 requires a separate written instruction explicitly referencing `PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md`.

**Owner name:** ______________________________________________________________________

**Signature:** _______________________________________________________________________

**Date:** ____________________________________________________________________________

**Phase 4 authorisation:** Not granted by this document. A separate written instruction explicitly referencing
`PROGRAMME_B_PHASE_4_AUDIT_SCOPE.md` is required.

---

Prepared as an administrative review artefact only. The separately authorised evidence-completion tests are recorded in
`PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`. No product implementation, Git mutation, release declaration or Phase 4
audit work was performed. The decision and exceptions are recorded; the owner name, signature and date remain blank for
owner completion.
