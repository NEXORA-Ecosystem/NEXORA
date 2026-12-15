# Programme B — Phase 4 Audit Scope

**Status:** PREPARED — **NOT AUTHORISED**  
**Prepared:** 2026-11-30  
**Purpose:** Define the future production-readiness verification scope after Phase 3 acceptance  
**Baseline HEAD:** `2203d916c4874e8bda020d1e089ee4cbc3a9493c`  
**Current programme position:** Phase 3 implementation and verification reported complete; Phase 3 owner acceptance pending; Phase 4 not started

> This document is administrative only. It does not authorise Phase 4, permit implementation changes, accept Phase 3,
> declare production readiness, or authorise any Git mutation. A separate written owner instruction explicitly
> referencing this document is required before work begins.

---

## 1. Entry criteria

Phase 4 may begin only after all of the following are recorded:

1. A signed or otherwise explicitly recorded owner decision on
   `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md`.
2. A separate written instruction authorising execution of this Phase 4 audit scope.
3. Confirmation that the two former Phase 3 evidence gaps are closed by the five-test Phase 3 target:
   - transaction rollback under injected failure;
   - non-numeric/invalid ID handling.
   The remaining edge limits (malformed JSON body, `limit` boundaries) must be accepted as exceptions or separately
   scoped; they are not new Phase 4 implementation work by default.
4. Confirmation that the Phase 2 risk register remains open unless separately closed by an authorised change.

## 2. Objective

Verify whether NEXORA is ready for a production-readiness decision. Phase 4 is an audit and verification phase, not an
implementation phase. It must produce evidence and a recommendation; it must not declare Production Release 1.0
readiness by itself.

## 3. Proposed scope

| Work package | Area | Intended verification |
|---|---|---|
| P4.1 | Compiler and language baseline | Confirm language conformance matrix, full test suite, formatting and diagnostic stability |
| P4.2 | NUF/HTTP runtime | Review handler routing, request/response semantics, headers, OpenAPI, middleware and error mapping |
| P4.3 | NDB and migrations | Review all configured drivers, migration lifecycle, transaction semantics and data integrity |
| P4.4 | Task Management API audit | Re-review CRUD, validation, filtering, persistence and the documented GET/POST-only endpoint adaptation |
| P4.5 | Security risk register | Assess the five registered Phase 2 risks: DB errors in handlers, handler path escape, cache bounds/eviction, handler timeout/cancellation, JS/Rust backend parity |
| P4.6 | CI and quality backlog | Record the 294 Clippy findings, separation of accepted exceptions from unresolved quality obligations, and the exact CI state |
| P4.7 | CLI and operational repeatability | Verify clean setup, migration, serve, backup/restore assumptions and host-specific toolchain requirements |
| P4.8 | Documentation and release evidence | Verify user docs, example docs, readiness matrix and evidence traceability |

## 4. Explicit out-of-scope items

Phase 4 must not:

- modify implementation code unless a separate written authorisation defines that work;
- add native `PUT`, `PATCH` or `DELETE` routing as part of an audit;
- claim formal acceptance of Phase 3;
- close the Phase 2 risk register without evidence and owner decision;
- waive the 294 Clippy backlog or describe CI as green;
- cut a release, create a tag, publish an artefact or claim NXL 1.0 readiness;
- begin any later programme phase;
- commit, stage, tag, push, pull, merge, branch, reset or rewrite Git history without separate authorisation.

## 5. Future framework enhancement to record

The Phase 3 API uses `POST /api/tasks/:id/update` and `POST /api/tasks/:id/delete` because the current router accepts
only `GET` and `POST`. Phase 4 should record native `PUT`, `PATCH` and `DELETE` routing as a **future NUF framework
enhancement**, not as something already delivered or silently accepted as full RESTful support.

## 6. Evidence requirements for any future Phase 4 run

If authorised, the Phase 4 verification report should include:

1. Baseline HEAD and final Git evidence with confirmation of no unauthorised mutation.
2. Exact commands, working directories, toolchain versions, exit codes and raw result lines.
3. Full workspace formatting, test and Clippy results, with the Clippy backlog reported honestly.
4. A risk-by-risk disposition for every Phase 2 open risk.
5. A traceability matrix from each production-readiness criterion to concrete evidence.
6. Clear separation between verified facts, recommendations and owner decisions.

## 7. Stop gates

Phase 4, if authorised, must stop before:

- any release readiness declaration;
- any release tag or publication;
- any implementation remediation not separately authorised;
- any later programme phase.

The outcome must be presented to the owner for a separate decision.

## 8. Authorisation block

**Authorisation to begin Phase 4:** Not granted.

**Separate written owner instruction required:** _________________________________________

**Owner name:** ______________________________________________________________________

**Signature:** _______________________________________________________________________

**Date:** ____________________________________________________________________________

---

This scope document was prepared without implementation work, repository mutation, release activity or Phase 4 audit execution.
