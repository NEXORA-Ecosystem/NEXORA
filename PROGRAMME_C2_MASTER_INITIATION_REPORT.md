# Programme C2 Master Initiation Report

**Programme:** NEXORA Programme C2 - Production Readiness and Ecosystem Development (initiation)
**Repository:** `C:\xampp\htdocs\nxl` | **Branch:** `main` | **HEAD:** `b7cd56f4dc8c99f7b4c003d7376b0399bc9818d0` (aligned with `origin/main`, clean)
**Previous programme:** Programme C1 / V-1 - CLOSED and accepted with cross-platform CI verification
**Mode:** assessment and planning only. No source, test, dependency, workflow or Git change was made.
**Companion documents (7):** `PROGRAMME_C2_CURRENT_STATE_AUDIT.md`, `PROGRAMME_C2_TECHNICAL_ARCHITECTURE_ASSESSMENT.md`, `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md`, `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md`, `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md`, `PROGRAMME_C2_ACCEPTANCE_AND_RELEASE_CRITERIA.md`, `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md`

---

## 1. Executive summary

NEXORA at `b7cd56f` is a working, test-backed language ecosystem: a full compiler pipeline (lexer → AST → HIR → NIR), an authoritative bytecode VM, JavaScript/native/WASM backends, a multi-file project system, a 13-namespace standard library, an axum-based web framework, a four-engine database layer, Android tooling, an LSP/debugger/IDE surface, installers and multi-platform release packaging. The workspace suite (53 targets, 1,365 tests) passes locally and in CI on Ubuntu, Windows and macOS (run `51411178335`, attempt 3).

It is **not production-ready**. The repository itself records P30 production release as BLOCKED, no clean-machine install has been demonstrated, and this assessment found three High open risks: no enforced capability sandbox, in-memory-only server state, and untested network database drivers.

Programme C2 should therefore focus on foundations in this order: measurable conformance first, then runtime gaps (filesystem integration, parity harness, TLS, capability enforcement, interruptibility), then web-framework completeness, database proof, distribution, reference applications, and release certification.

## 2. Current repository baseline

| Item | Value |
|---|---|
| Branch / HEAD | `main` / `b7cd56f` (parent `5f957c3`, the C1/V1 implementation commit) |
| Working tree | clean; no staged or untracked files |
| CI | run `51411178335` (#29), attempt 3, all 7 jobs SUCCESS |
| Test suite | 53 targets, 1,365 passed, 0 failed (Windows local; same target set in CI) |
| Compiler | `nxl-compiler 0.1.1` (`nxlc`), rustc/cargo 1.100.0 |
| Scale | 36 source modules (~1.3 MB), 50 test files, 74 root docs, 34 `docs/` files, `specifications/` with grammar, spec, conformance, design docs |

## 3. Programme C1 handover

The C1/V1 programme is accepted and its final record is committed (`b7cd56f`). `PROGRAMME_C1_V1_FINAL_SECURITY_ACCEPTANCE_REPORT.md` is the superseding acceptance record and accurately records run `51411178335` attempt 3, commit `5f957c3`, all seven jobs green, and AC-15 PASS. Earlier phase reports (C1 acceptance, V1-P1/P2/P3) retain their as-of-date statuses - including AC-15 NOT VERIFIED - and are not rewritten; the final record supersedes them.

Accepted residual risks carried into C2: in-memory sessions/users, cookie attributes not emitted by the framework, non-cancellable blocking work, FFI-thread context boundary, filesystem TOCTOU, NXL `std::fs` not yet fully integrated, and pre-existing test flakes.

## 4. Current architecture maturity

| Area | Maturity |
|---|---|
| Front end (lexer/parser/HIR/NIR) | Maturing - coherent layering, but `nir.rs` is 499 KB |
| VM | Mature within its design - authoritative and heavily tested |
| Backends | Early - JS partial by design, native limited, WASM experimental |
| Execution model | Working - OS-thread tasks, context propagation now correct at known spawn sites; no fuel/resource accounting |
| Web framework | Working prototype - real server, GET/POST, in-memory auth/sessions, no rate limiting |
| Database | Working abstraction - four engines, one verified (SQLite) |
| Standard library | Broad but uneven - no TLS client, fs not NXL-callable, several namespaces VM-only |
| Tooling | Substantial CLI; local-only package registry |
| Mobile/desktop | Android only (APK build, on-device unverified); desktop not implemented |
| Release engineering | Green CI and packaging; no coverage, signing or clean-machine evidence |

## 5. Major strengths

1. One semantic authority (VM) with several emitters and loud, documented refusals rather than silent miscompilation.
2. Real multi-file project system with cycle detection and qualified names.
3. Strong test culture: 1,365 tests and a green three-OS CI baseline.
4. Genuine web stack with confined handler paths, bounded program cache, per-request VM, and (post-C1) CSPRNG sessions with TTL.
5. Four-engine database abstraction behind one query builder with a bounded pool.
6. Honest platform policy (`platforms.rs` evidence tiers) and honest status documentation.
7. Offline SHA-256 package integrity and a local registry contract that already works.
8. Extensive specification and design corpus under `specifications/`.

## 6. Technical deficiencies

- No executable conformance matrix; backend capability sets live in code paths.
- No VM fuel/memory accounting; blocking handler work cannot be cancelled.
- Capability model defined but unenforced.
- HTTP methods limited to GET/POST; sessions/users in memory; no rate limiting; no WebSocket auth.
- Network database drivers lack live-server tests.
- No TLS in the HTTP client; `std::fs` not fully integrated into NXL.
- No live package registry; no package signing/trust root.
- Android-only mobile; no desktop adapter; iOS absent.
- No coverage, release signing or reproducible-build evidence.
- Documentation/evidence drift (`platforms.rs` tiers vs green CI; NUF header verbs claim).

## 7. Security risks

From `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md` (fresh assessment; C1-remediated items are recorded as closed, not reopened):

- **High:** SR-C2-01 capability sandbox unenforced; SR-C2-02 in-memory session/user state; SR-C2-11 network DB drivers unverified.
- **Medium:** cookie attributes not emitted; non-cancellable blocking work; FFI-thread context boundary; FS TOCTOU; no TLS client; GET/POST only; no rate limiting; unauthenticated WebSocket upgrades; local-only registry without signatures; unsigned installers.
- **Low/Informational:** secrets in environment/manifest, pre-existing test flakes, OpenAPI accuracy unverified, no reproducible builds, 230 transitive dependencies (currently advisory-clean), JS backend namespace gaps.
- **No Critical open risk** was found: the pre-C1 remote-adjacent issues (predictable tokens, unbounded sessions, no body limit, path traversal) are closed.

## 8. Workstream priorities

1. **WS-04 Specification and Conformance** - first; defines what "implemented" means and feeds the parity matrix.
2. **WS-01 Core Runtime and Execution Architecture** - highest architectural impact (fs integration, parity harness, TLS, capability design, interruptibility, fuel, WASM).
3. **WS-02 NUF Framework Completeness** - verbs, persistence, rate limiting, middleware, observability.
4. **WS-03 NDB Database Reliability** - prove the four engines against live servers.
5. **WS-05 CLI, Package Manager and Tooling** - clean-machine installs, registry protocol design, package trust.
6. **WS-06 Application Ecosystem** - enterprise/e-commerce reference apps, desktop/mobile decisions.
7. **WS-07 Quality and Release Certification** - coverage, signing, gate automation, CI expansion.

## 9. Dependencies

See `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md`. Critical nodes: WS-04-T1/T2/T5 → WS-01-T2; WS-03-T1 → WS-02-T2 → WS-06-T1/T2; C2-07-T1 and C2-05-T1 → C2-07-T3. Owner-decision gates: SSRF/fs and capability defaults, TLS dependency, CI workflow changes, desktop toolkit, registry direction, and each phase itself.

## 10. Proposed implementation phases

| Phase | Name | Workstream | Complexity |
|---|---|---|---|
| C2-P1 | Executable Conformance Baseline | WS-04 | M-L |
| C2-P2 | Runtime Foundation Completion | WS-01 | XL |
| C2-P3 | NUF Production Completeness | WS-02 | L |
| C2-P4 | NDB Multi-Engine Reliability | WS-03 | L |
| C2-P5 | CLI, Package Manager and Distribution | WS-05 | L |
| C2-P6 | Application Ecosystem | WS-06 | XL |
| C2-P7 | Release Certification | WS-07 | L |

Full 14-field definitions per phase: `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md`.

## 11. Estimated complexity

Overall Programme C2 is **XL** (well beyond a single increment). The first phase (conformance) is M-L and test-only; runtime is the largest (XL); NUF, NDB, tooling and certification are L each; ecosystem is XL. Estimates are engineering ranges, not commitments, and assume owner decisions are answered promptly.

## 12. Release readiness assessment

**Current tier: T0 (development) with a green three-OS CI baseline.** Not T1 formally (no signed artifacts, no coverage record), far from T2/T3. The gap to a dependable production ecosystem is large but well-structured: the foundations exist, and the missing pieces are measurable.

## 13. First implementation phase recommendation

**Phase 1 - Executable Conformance Baseline (WS-04: C2-04-T1, T2, T5).** It is on the critical path for the parity harness, carries no runtime risk, is test-and-documentation only, and converts every later "implemented" claim into checkable evidence. Details: `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md`.

## 14. Explicit owner decisions required

1. Approve Phase 1 (conformance baseline) for implementation.
2. Confirm the SSRF/fs and capability defaults before WS-01 runtime work (C2-01-T4).
3. Approve a TLS dependency when C2-01-T3 is proposed.
4. Approve CI workflow changes for database services, WASM build, Windows release build, caching and signing (WS-03, WS-07).
5. Choose the desktop UI toolkit direction (C2-06-T3).
6. Choose the registry protocol direction (C2-05-T2).
7. Approve each later phase separately.

## 15. Honest assessment

NEXORA is a genuinely working language implementation with a real web stack, real database layer and an unusually strong test culture for its age - and a green three-OS CI baseline. It is also clearly pre-production: server state is ephemeral, the sandbox is not enforced, only one database engine is proven, one mobile platform exists with unverified runtime, there is no desktop target, no live registry, and no release certification. The distance to a dependable production-oriented ecosystem is measured in phases, not patches - but the architecture is sound enough that the work is completion and verification rather than redesign.
