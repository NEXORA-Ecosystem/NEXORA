# Programme C2 Workstream Dependency Matrix

**Programme:** NEXORA Programme C2 | **Baseline:** `b7cd56f` | **Mode:** planning only
**Companion documents:** `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md` (task register), `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md`
Task IDs (`C2-<workstream>-T<n>`) are defined in the roadmap and used identically here. `A -> B` means B depends on A.

---

## 1. Workstreams

| ID | Workstream | Phase |
|---|---|---|
| WS-04 | Language Specification and Conformance | Phase 1 |
| WS-01 | Core Runtime and Execution Architecture | Phase 2 |
| WS-02 | NUF Framework Completeness | Phase 3 |
| WS-03 | NDB Database Reliability and Integration | Phase 4 |
| WS-05 | CLI, Package Manager and Developer Tooling | Phase 5 |
| WS-06 | Application Ecosystem and Project Generation | Phase 6 |
| WS-07 | Quality Assurance and Release Certification | Phase 7 |

The seven mandated workstreams are retained unchanged in name and intent. Only their execution order is changed (WS-04 first), justified below.

## 2. Workstream-level graph

```
WS-04 (spec/conformance) ──┬──> WS-01 (parity harness reads capability matrix)
                           ├──> WS-02 (verbs/OpenAPI must match the spec)
                           └──> WS-07 (conformance gate)
WS-01 (runtime: fs, TLS, capabilities, limits)
    ├──> WS-02 (server security stack, sessions persistence depends on DB)
    └──> WS-07 (security tests)
WS-03 (DB live tests) ──┬──> WS-02 (persistent sessions)
                       └──> WS-06 (reference apps)
WS-02 ──> WS-06 (web reference apps)
WS-05 (registry design) ──> WS-07 (supply-chain gate)
WS-01..WS-06 ──> WS-07 (final certification)
```

## 3. Why WS-04 is first

1. Every later claim ("implemented", "supported", "conformant") needs an authoritative definition and an executable matrix; otherwise each workstream invents its own evidence.
2. It is test-only work with no runtime risk, so it can land while the machine and the owner decisions for runtime work are being prepared.
3. WS-01's parity harness (C2-01-T2) consumes the capability matrix produced here (C2-04-T5).
4. It reduces documentation drift (W13) immediately.

## 4. Task-level dependency edges

| Task | Depends on | Why |
|---|---|---|
| C2-04-T2 | C2-04-T1 | The harness needs the reconciled spec |
| C2-04-T3 | C2-04-T2 | Golden diagnostics plug into the harness |
| C2-04-T5 | C2-04-T1 | Matrix derives from the authoritative spec |
| C2-01-T1 | C2-04-T1 | Exposing `std::fs` to NXL must be specified first |
| C2-01-T2 | C2-04-T5 | Parity harness runs the declared matrix |
| C2-01-T4 | C2-01-T1, C2-01-T3 | Capability defaults depend on fs/http surface |
| C2-01-T5 | C2-01-T4 | Cancellation design follows sandbox/runtime decisions |
| C2-01-T6 | C2-01-T5 | Fuel accounting fits the cancellation checkpoints |
| C2-01-T7 | C2-01-T2 | WASM completion verified by the harness |
| C2-02-T1 | C2-04-T1 | Verbs are specified |
| C2-02-T2 | C2-02-T1, C2-03-T1 | Persistence needs routing + live DB tests |
| C2-02-T3 | C2-02-T1 | Rate limiting in the middleware stack |
| C2-02-T9 | C2-02-T1 | OpenAPI reflects final methods |
| C2-03-T2 | C2-03-T1 | Stress against live servers |
| C2-03-T3 | C2-03-T1 | Backup/restore needs live drivers |
| C2-05-T1 | release artifacts | Clean-machine install needs the official archive |
| C2-05-T4 | C2-05-T2 | Signing follows registry protocol |
| C2-06-T1 | C2-02-T2, C2-02-T5 | Enterprise app needs persistent auth and middleware |
| C2-06-T2 | C2-06-T1 | E-commerce builds on the enterprise app |
| C2-06-T5 | C2-06-T4 | Cross-platform mobile needs the iOS path where available |
| C2-07-T3 | C2-07-T1, C2-05-T1 | Release gate needs coverage and clean-machine evidence |
| C2-07-T5 | C2-07-T4 | Benchmarks run in expanded CI |

## 5. Critical path

```
C2-04-T1 -> C2-04-T2 -> C2-04-T5 -> C2-01-T2 -> C2-01-T7
C2-04-T1 -> C2-01-T1 -> C2-01-T4 -> C2-01-T5 -> C2-01-T6
C2-03-T1 -> C2-02-T2 -> C2-06-T1 -> C2-06-T2
C2-07-T1 + C2-05-T1 -> C2-07-T3
```

The two most constrained nodes are **C2-03-T1** (live database services + owner-approved CI change) and **C2-01-T4/T5** (security policy design decisions). Both need owner input early.

## 6. Parallelisable tracks

| Track | Tasks | Can start |
|---|---|---|
| A: Conformance | C2-04-T1..T5 | Phase 1 |
| B: Runtime security | C2-01-T1..T6 | Phase 2 (after T1/T5 of A) |
| C: Database | C2-03-T1..T5 | Phase 4 (independent; needs services) |
| D: Tooling design | C2-05-T2, T3 | any time (design-only) |
| E: Measurement | C2-07-T1, T4 | any time (T4 needs workflow approval) |
| F: NUF | C2-02-T1, T3, T5 | Phase 3 (T1 needs A) |

Do not run B and F simultaneously before C2-02-T1 lands, because both touch `web.rs`/`nuf.rs`; the roadmap orders them.

## 7. Environment-blocked items

| Task | Blocker | Unblock |
|---|---|---|
| C2-03-T1 | No DB servers; CI services need owner approval | Owner-approved service containers or local Docker |
| C2-05-T1 | No clean-machine environments | Owner-provided VMs/containers |
| C2-06-T4 | No macOS/Xcode | Owner macOS runner |
| C2-06-T6 | No Android device | Device or CI emulator |
| C2-06-T3 | Desktop toolkit decision | Owner decision |

## 8. Owner-decision gates

1. Phase 1 approval (now).
2. SSRF/fs strictness and capability defaults (C2-01-T4).
3. TLS dependency addition (C2-01-T3).
4. CI workflow changes for DB services / wasm / Windows release / caching (C2-03-T1, C2-07-T4).
5. Desktop toolkit (C2-06-T3).
6. Registry protocol direction (C2-05-T2).
7. Each later phase itself.

## 9. Reading the matrix

Edges express **validation** dependencies: code may be drafted earlier, but a task is not accepted until its prerequisite evidence exists. Any edge change must update this document and the roadmap together.
