# Programme B — Phase 3 Coding-Agent Prompt

**Status:** AUTHORISED FOR EXECUTION — 2026-11-30  
**Phase 2 was accepted with documented exceptions on 2026-11-28. A separate written owner instruction explicitly authorising this prompt was issued on 2026-11-30.**  
**Prepared:** 2026-11-28  
**Baseline at preparation:** HEAD `2203d916c4874e8bda020d1e089ee4cbc3a9493c`

This document is administrative only. It does not implement Phase 3, modify implementation files, or change the programme status.

---

## Prompt to issue after explicit Phase 2 acceptance

```text
Programme B — Phase 3: Database-Backed Application Demonstration

PRECONDITION — HARD GATE
Before starting, verify that a written owner acceptance artefact for Programme B Phase 2 exists and that a separate written instruction authorises execution of this exact Phase 3 prompt. If either is absent, stop immediately and report that Phase 3 is not authorised. Do not infer acceptance from passing gates, from this prompt being prepared, or from administrative documentation.

TASK
Implement a complete working reference application, the NEXORA Task Management API, using NXL-authored handlers, HTTP interfaces, JSON operations and NDB database connectivity. The application must demonstrate that the Phase 2 foundation supports a real database-backed product flow, not merely isolated compiler features.

BASELINE PROTECTION
1. Record `git rev-parse HEAD` at task start and include it in the implementation report. The expected baseline is the Phase 2 state recorded at preparation (`2203d91`), unless the owner has explicitly recorded a different post-acceptance baseline.
2. Preserve all Phase 1 and Phase 2 work. Do not amend, reset, rebase, squash, or rewrite history.
3. Do not commit, stage, tag, push, pull, merge, branch, or otherwise mutate Git state without separate explicit authorisation. Report `git status --short` and `git diff --stat` in the evidence.
4. Keep changes inside the authorised Phase 3 application scope. Do not refactor unrelated compiler, framework, or test code.

IMPLEMENTATION SCOPE
Create the reference application under `examples/task-management-api/` (or the closest existing examples convention if that path conflicts with repository structure; record the chosen path and rationale).

The application must demonstrate:
- Create, read, update and delete (CRUD) operations for tasks.
- JSON API endpoints with consistent request and response shapes.
- Route parameters and query parameters reaching NXL-authored handlers.
- Database migrations and parameterised NDB queries; never concatenate untrusted input into SQL.
- Input validation and structured error responses.
- Explicit HTTP status codes and response headers.
- Application execution through the NEXORA CLI, not through a bespoke test-only launcher.
- Automated HTTP and database integration tests that are repeatable from a clean project setup.

Suggested endpoint shape (adjust only with recorded rationale):
- `POST /tasks` — create a task from a JSON body.
- `GET /tasks` — list tasks, with query parameters such as `status` and `limit`.
- `GET /tasks/:id` — read one task.
- `PUT /tasks/:id` or `PATCH /tasks/:id` — update a task.
- `DELETE /tasks/:id` — delete a task.

Suggested task fields: `id`, `title`, optional `description`, `completed` status, and timestamps. Use the project's existing NDB migration and driver infrastructure.

USE EXISTING INFRASTRUCTURE
- Reuse the implemented Rust HTTP server, NUF request/response values, JSON operations, NDB bridge and CLI.
- Do not rebuild the HTTP server, database drivers, migration system, JSON parser, or framework components.
- Application business logic must be authored in NXL handlers. Rust changes are permitted only where a demonstrated integration gap prevents the demonstration, and each such change must be recorded with evidence and approved by a stop-for-approval gate before it is considered in scope.

EXCLUSIONS
- No new framework features beyond what the demonstration requires.
- No Programme B Phase 4 production-readiness audit work.
- No release tag, 1.0 readiness claim, or formal Phase 3 acceptance declaration.
- No unrelated refactoring or silent closure of the Phase 2 untested security risks. Those risks remain documented as risks: DB errors inside handlers, symlink-style handler path escape, cache bounding/eviction, handler timeout/cancellation, and JS/Rust backend parity.

EVIDENCE REQUIREMENTS
Produce `PROGRAMME_B_PHASE_3_IMPLEMENTATION_REPORT.md` and `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`. Include:
1. Baseline HEAD, final `git status --short`, `git diff --stat`, and explicit confirmation of no Git mutations.
2. Exact commands, exit codes and raw test-result lines for:
   - `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check`
   - the application's HTTP and database integration tests
   - `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` (record any serialized-test-thread precaution and confirm all targets ran with 0 ignored and 0 filtered)
   - `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` (record the current backlog honestly; do not declare CI green)
3. Clean project setup and migration evidence.
4. HTTP request/response transcripts covering CRUD, route parameters, query parameters, status codes, headers, validation failures and structured errors.
5. Database persistence evidence showing records survive across CLI invocations.
6. CLI execution evidence for the application.
7. A mapping from each acceptance criterion below to the evidence that satisfies it.
8. A minimal evidence-backed update to the verification snapshot in `PRODUCTION_READINESS.md`.

ACCEPTANCE CRITERIA
- Clean project setup succeeds from the documented instructions.
- Migration succeeds and is repeatable.
- CRUD operations work through real HTTP against a real configured database.
- JSON request and response shapes are valid and consistent.
- Route and query parameters reach NXL handlers and affect behaviour.
- Validation failures produce structured error responses and correct HTTP status codes.
- Response headers and content types are correct.
- Records persist across process/CLI restarts.
- Automated HTTP and database integration tests pass and are repeatable.
- No Git mutation, release declaration, or Phase 4 work occurs.

ENVIRONMENT NOTES
Use the MSVC host toolchain (`stable-x86_64-pc-windows-msvc`) under `vcvars64.bat`; the GNU host path remains unusable on this host because of the `dlltool`/assembler failure. Record the exact toolchain versions. If test threads must be serialized to avoid the known concurrent `rustc` spawn issue in `p6_rust_tests`, document the reason and confirm that no test was skipped.

STOP-FOR-APPROVAL GATE
After implementation and verification, stop. Do not begin Phase 4, do not declare release readiness, and do not accept Phase 3 yourself. Present the implementation report, verification report, readiness update and Git evidence, then await a separate owner decision.
```

---

## Authorisation note

This prompt is prepared in advance. Its execution requires:

1. A recorded formal acceptance decision for Programme B Phase 2.
2. A separate written owner instruction authorising Phase 3 and referencing this prompt.
3. Continued observance of the Git protection and stop-for-approval rules embedded in the prompt.
4. On 2026-11-30 the owner issued: "Explicit authorize execution of PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md Begin programme B Phase 3 now." This is the separate written authorisation and is recorded here.
