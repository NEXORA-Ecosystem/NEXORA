# Programme C2 Phase 1 Implementation Proposal - Executable Conformance Baseline

**Programme:** NEXORA Programme C2 | **Baseline:** `b7cd56f` | **Status:** IMPLEMENTED - awaiting owner-authorised commit/push for three-platform CI
**Tasks in scope:** C2-04-T1, C2-04-T2, C2-04-T5 (C2-04-T3/T4 follow in the next phase increment)
**Outcome:** implementation complete; local Windows MSVC validation green. See `PROGRAMME_C2_PHASE_1_COMPLETION_REPORT.md`. This document remains the approved scope record, not a claim of CI acceptance.

---

## 1. Why this phase is first

1. Every later workstream's claim ("implemented", "supported", "fixed") needs an authoritative definition and a machine-checked matrix. Without it, evidence stays anecdotal (architecture assessment W2/W3).
2. WS-01's parity harness (C2-01-T2) consumes the backend capability matrix produced here (C2-04-T5), so this is on the critical path of the runtime work.
3. It is test-and-documentation work: no runtime behaviour changes, hence the lowest-risk phase that still creates permanent value.
4. It immediately reduces documentation drift (a spec listed as "implemented subset", a conformance matrix that is prose only, and backend support scattered in prose).

## 2. Exact implementation objectives

1. **C2-04-T1 - Reconcile the authoritative specification.** Produce one source of truth with an explicit split between implemented and design-level features, reconciling `specifications/language-specification.md`, `specifications/language-conformance.md`, `docs/04-language-reference.md` and `specifications/nxl-grammar.ebnf`. Every "implemented" row must name its test.
2. **C2-04-T2 - Make the matrix executable.** Encode the matrix as data consumed by a new test harness that executes representative NXL programs and asserts: positive output on the VM, negative rejection with the exact diagnostic code, and backend-specific outcomes where declared.
3. **C2-04-T5 - Publish the backend capability matrix.** Declare per backend (VM, JS, WASM, native) which matrix features are supported, refused, or compile-only. The declaration is data (single source), and the published Markdown table is checked against it so the docs cannot drift.

## 3. Proposed file scope

| File | Purpose | Type |
|---|---|---|
| `specifications/language-conformance.md` | Reconciled matrix (IDs, status, test references) | Documentation |
| `specifications/language-specification.md` | Implemented/design split annotations | Documentation |
| `docs/04-language-reference.md` | Align with the reconciled matrix | Documentation |
| `specifications/backend-capability-matrix.md` (new) | Generated/published matrix | Documentation |
| `compiler/tests/conformance_tests.rs` (new) | Harness: matrix data + execution + doc consistency checks | Test only |

**No production source file is expected to change.** If the harness exposes a real divergence, it is recorded as a known failure with evidence (the fix belongs to WS-01), not hidden or skipped - or the phase stops and reports it if it blocks the gate.

## 4. Expected behaviour

- `cargo test --test conformance_tests` runs every matrix row:
  - positive rows: compile and run on the VM, assert exact output;
  - negative rows: assert the exact `NXL####` diagnostic code;
  - backend rows: for JS run through Node (available in CI), assert identical output or the documented refusal code; for WASM/native, assert the declared compile-only outcome until an execution runtime is part of the toolchain.
- A doc-consistency test fails if `specifications/language-conformance.md` or `backend-capability-matrix.md` lists a different set of IDs than the code data.
- The harness fails when a row has no test (coverage gate), rather than silently passing.

## 5. Regression tests

- The existing 1,365-test workspace suite must stay green (no test modified or removed).
- The harness itself must be tested: a deliberately unlisted row or mismatched doc must fail the gate (a `#[should_panic]`-style or data-level unit test).
- No sleeps or network access in the harness except local Node execution already used by parity tests.

## 6. Full workspace validation

`cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` must remain at 0 failed, plus fmt, clippy `-D warnings`, audit, release build.

## 7. Cross-platform validation requirements

- The harness must be OS-independent (temp dirs via `std::env::temp_dir()`, no path separators in NXL source, no shell commands).
- After owner commit/push, CI must pass on Ubuntu, Windows and macOS (all three test legs plus fmt/clippy/audit/build). One platform is not certification.
- Node must be available for JS rows; rows must skip **only** if `node_available()` is false, matching the existing frontend-test convention, and the skip must be visible in the capability matrix as environment-dependent.

## 8. Risks and rollback

| Risk | Mitigation |
|---|---|
| Matrix rows expose existing divergences | Record as known failures with owner-visible evidence; do not weaken or delete rows |
| Spec reconciliation finds contradictions | Stop and submit them as owner decisions rather than choosing silently |
| Harness becomes slow | Keep programs minimal; group by target; target < 60 s |
| Documentation/code drift returns | The consistency test enforces equality from the single data source |
| Wrong assumption about WASM execution | Declare compile-only until a wasm runtime exists in the toolchain |

Rollback: the phase is documentation + one new test file; reverting it has no runtime impact.

## 9. Acceptance criteria

1. The reconciled spec exists with implemented/design split and a test reference per implemented feature.
2. `compiler/tests/conformance_tests.rs` executes every matrix row; a missing row fails.
3. The backend capability matrix is data-driven and the published Markdown matches it.
4. Positive, negative and diagnostic rows are all represented (at least one of each per major language area: declarations, statements, expressions, operators, types, modules/stdlib, backends).
5. Workspace suite green: 0 failed; fmt/clippy/audit/release exit 0.
6. CI green on Ubuntu, Windows and macOS for the pushed commit.
7. No production source file changed.

## 10. Approval requested

Owner approval is requested for Phase 1 scope as defined above. On approval the implementation follows the eleven-step governance record and stops at the phase boundary for acceptance. Programme C2 implementation beyond this phase is not authorised by this document.
