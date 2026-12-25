# Programme C2 Implementation Roadmap

**Programme:** NEXORA Programme C2 | **Baseline:** `b7cd56f` | **CI:** run `51411178335` attempt 3 green
**Companion documents:** `PROGRAMME_C2_CURRENT_STATE_AUDIT.md`, `PROGRAMME_C2_TECHNICAL_ARCHITECTURE_ASSESSMENT.md`, `PROGRAMME_C2_SECURITY_AND_RISK_REGISTER.md`, `PROGRAMME_C2_WORKSTREAM_DEPENDENCY_MATRIX.md`, `PROGRAMME_C2_ACCEPTANCE_AND_RELEASE_CRITERIA.md`, `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md`
**Mode:** planning only. No task below has been implemented.

Complexity scale: **S** <= 2 engineer-days, **M** 3-5, **L** 6-10, **XL** > 10 (rough, not a commitment).

---

## 1. Task register (IDs used across all C2 documents)

### WS-04 Language Specification and Conformance (C2-04)
| ID | Pri | State | Deliverable |
|---|---|---|---|
| C2-04-T1 | P1 | PI | Authoritative specification reconciliation (implemented vs design split) |
| C2-04-T2 | P1 | NI | Executable conformance matrix harness |
| C2-04-T3 | P2 | NI | Diagnostic golden tests |
| C2-04-T4 | P2 | NI | Versioned language compatibility policy |
| C2-04-T5 | P2 | NI | Published backend capability matrix |

### WS-01 Core Runtime and Execution Architecture (C2-01)
| ID | Pri | State | Deliverable |
|---|---|---|---|
| C2-01-T1 | P1 | NI | `std::fs` wired into NXL with FS-1 policy end to end |
| C2-01-T2 | P1 | NI | Backend parity harness generated from the capability matrix |
| C2-01-T3 | P1 | NI | TLS for `std::http` (new dependency - owner approval) |
| C2-01-T4 | P1 | NI | Capability enforcement design and sandbox mode |
| C2-01-T5 | P2 | NI | Interruptible execution design (cooperative checkpoints; timeout-restoration tests) |
| C2-01-T6 | P2 | NI | VM fuel/memory accounting |
| C2-01-T7 | P2 | PI | WASM subset completion for the declared matrix |
| C2-01-T8 | P3 | NI | FFI/external-thread context boundary documentation |

### WS-02 NUF Framework Completeness (C2-02)
| ID | Pri | State | Deliverable |
|---|---|---|---|
| C2-02-T1 | P1 | NI | PUT/PATCH/DELETE routing + tests |
| C2-02-T2 | P1 | NI | Persistent sessions/users (SQLite first) + cookie attributes |
| C2-02-T3 | P1 | NI | Rate-limiting middleware |
| C2-02-T4 | P2 | PI | Middleware composition + configurable auth guard/CORS |
| C2-02-T5 | P2 | PI | WebSocket auth and backpressure |
| C2-02-T6 | P2 | PI | File uploads and request validation |
| C2-02-T7 | P2 | PI | Production logging/observability |
| C2-02-T8 | P3 | NI | API versioning |
| C2-02-T9 | P2 | IBNV | OpenAPI accuracy verification |

### WS-03 NDB Database Reliability and Integration (C2-03)
| ID | Pri | State | Deliverable |
|---|---|---|---|
| C2-03-T1 | P1 | IBPV | Live-server integration matrix for PostgreSQL/MySQL/MariaDB |
| C2-03-T2 | P1 | IBPV | Pool stress and limit tests |
| C2-03-T3 | P2 | UNK | Backup/restore verification |
| C2-03-T4 | P2 | UNK | Cross-driver migration audit evidence |
| C2-03-T5 | P3 | UNK | Type-mapping documentation |

### WS-05 CLI, Package Manager and Tooling (C2-05)
| ID | Pri | State | Deliverable |
|---|---|---|---|
| C2-05-T1 | P1 | NI/BE | Clean-machine installation verification per OS |
| C2-05-T2 | P1 | NI | Network registry protocol design |
| C2-05-T3 | P2 | UK | CLI command status matrix |
| C2-05-T4 | P2 | NI | Package signing/trust model |
| C2-05-T5 | P3 | UK | Upgrade/rollback strategy |

### WS-06 Application Ecosystem and Project Generation (C2-06)
| ID | Pri | State | Deliverable |
|---|---|---|---|
| C2-06-T1 | P2 | NI | Enterprise reference application |
| C2-06-T2 | P2 | NI | E-commerce reference application |
| C2-06-T3 | P2 | NI | Desktop UI adapter (NUI) |
| C2-06-T4 | P2 | NI/BE | iOS target feasibility (macOS/Xcode required) |
| C2-06-T5 | P2 | NI | Cross-platform mobile reference application |
| C2-06-T6 | P3 | PI/BE | Android on-device verification |

### WS-07 Quality Assurance and Release Certification (C2-07)
| ID | Pri | State | Deliverable |
|---|---|---|---|
| C2-07-T1 | P1 | NI | Coverage measurement and threshold |
| C2-07-T2 | P1 | NI | Release signing and provenance policy |
| C2-07-T3 | P1 | NI | Release gate automation |
| C2-07-T4 | P2 | PI | CI expansion (WASM build, Windows release build, caching, DB services, flake triage) |
| C2-07-T5 | P2 | PI | Benchmark tracking |
| C2-07-T6 | P2 | PI | Fuzzing in CI |
| C2-07-T7 | P3 | PI | Platform evidence matrix refresh |
| C2-07-T8 | P3 | PI | Documentation reconciliation |

---

## 2. Phase 1 - Executable Conformance Baseline (WS-04)

1. **Phase identifier:** C2-P1.
2. **Objective:** establish one authoritative definition of NEXORA's implemented language and make the conformance matrix executable, so every later workstream has objective evidence.
3. **Technical scope:** reconcile `specifications/language-specification.md`, `docs/04-language-reference.md`, `specifications/language-conformance.md`; build a harness mapping matrix rows to tests; publish the backend capability matrix as data.
4. **Exact source areas likely affected:** `specifications/*.md`, `docs/04-language-reference.md` (documentation), new test harness under `compiler/tests/` or `compiler/src` test modules; **no production source change is expected**.
5. **Dependencies:** none; baseline green.
6. **Security considerations:** test-only; must not weaken or skip existing tests; harness must fail on unlisted rows rather than silently pass.
7. **Expected deliverables:** reconciled spec, executable matrix, capability matrix data file, diagnostic golden-test scaffold.
8. **Test strategy:** matrix coverage gate; positive/negative/diagnostic cases; existing 1,365-test suite must stay green.
9. **Acceptance criteria:** every matrix row maps to at least one automated test; `cargo test --workspace --no-fail-fast` green; no production source change.
10. **Risks:** matrix rows may expose real divergences that must be recorded (not hidden); spec reconciliation may reveal contradictions needing owner decisions.
11. **Estimated complexity:** M-L.
12. **Required external infrastructure:** none.
13. **Exit criteria:** the acceptance criteria of `PROGRAMME_C2_PHASE_1_IMPLEMENTATION_PROPOSAL.md` met, CI green on the pushed commit.
14. **Owner approval gate:** required before implementation.

## 3. Phase 2 - Runtime Foundation Completion (WS-01)

1. **Phase identifier:** C2-P2.
2. **Objective:** close the runtime gaps that limit correctness, security and measurability: NXL filesystem access, backend parity, TLS client, capability enforcement, interruptibility, resource accounting.
3. **Technical scope:** `stdlib.rs`, `vm.rs`, `backend.rs`, `wasm_backend.rs`, `security.rs`, `Cargo.toml` (only with approval).
4. **Exact source areas:** stdlib fs/http modules; vm execution loop and step policy; backend capability declarations; wasm emitter; security capability struct.
5. **Dependencies:** C2-04-T1/T5.
6. **Security considerations:** SR-C2-01 (capabilities), SR-C2-04 (blocking), SR-C2-07 (TLS), SR-C2-17 (policy defaults); every new default must be an explicit owner decision; no weakening of the C1 policies.
7. **Expected deliverables:** fs callable and confined; parity harness green; TLS client; capability design approved and implemented behind a mode; checkpoint-based interruption; fuel accounting; WASM subset complete.
8. **Test strategy:** adversarial policy tests, parity golden programs on every backend, timeout-restoration tests, resource-limit tests, full workspace.
9. **Acceptance criteria:** capability matrix fully green for declared features; a runaway program is stopped by fuel; no existing test weakened; CI 3 OS green.
10. **Risks:** TLS adds dependencies (supply chain); capability defaults could break existing programs; VM changes are deep (regression risk) - mitigated by conformance and the full suite.
11. **Estimated complexity:** XL.
12. **Required external infrastructure:** none locally; CI.
13. **Exit criteria:** all P1 runtime tasks accepted with evidence.
14. **Owner approval gate:** required.

## 4. Phase 3 - NUF Production Completeness (WS-02)

1. **Phase identifier:** C2-P3.
2. **Objective:** make NUF capable of modern web applications: full HTTP methods, persistent secure sessions, rate limiting, middleware composition, WebSocket auth, uploads, observability.
3. **Technical scope:** `web.rs`, `nuf.rs`, `handler.rs`, `html.rs`, tests.
4. **Exact source areas:** route registration, session/auth stores, middleware stack, WS handlers, OpenAPI, cookie helpers.
5. **Dependencies:** C2-02-T1 needs WS-04; C2-02-T2 needs C2-03-T1.
6. **Security considerations:** SR-C2-02, SR-C2-03, SR-C2-08, SR-C2-09, SR-C2-10; session fixation, cookie flags, CSRF on new verbs, upload size/type limits.
7. **Expected deliverables:** verbs routed and tested; persisted sessions with cookie attributes; rate limiter; configurable middleware; authenticated WS; validated OpenAPI.
8. **Test strategy:** per-verb routes, session persistence across restart, burst/429, WS auth, upload limits, adversarial traversal/oversize, full workspace.
9. **Acceptance criteria:** a documented sample app uses all verbs and persistent sessions; no 405 regressions; CI green.
10. **Risks:** method routing touches every route test; persistence changes auth semantics; cookie security must not regress.
11. **Estimated complexity:** L.
12. **Required external infrastructure:** none (SQLite) / DB services for multi-engine persistence.
13. **Exit criteria:** P1 NUF tasks accepted.
14. **Owner approval gate:** required.

## 5. Phase 4 - NDB Multi-Engine Reliability (WS-03)

1. **Phase identifier:** C2-P4.
2. **Objective:** prove and harden the four database engines against live servers.
3. **Technical scope:** `ndb.rs`, `ndb_tests.rs`, CI services (owner approval).
4. **Exact source areas:** driver connection code, pool, migrations, error mapping, backup/restore.
5. **Dependencies:** none for SQLite; CI services approval for network engines.
6. **Security considerations:** credential handling (SR-C2-14/15), SQL parameterisation (already typed), least-privilege test users.
7. **Expected deliverables:** one integration suite that passes on SQLite, PostgreSQL, MySQL, MariaDB; pool stress results; backup/restore evidence.
8. **Test strategy:** live servers via service containers or documented local docker; concurrent pool tests; migration round-trips.
9. **Acceptance criteria:** identical suite green on all four engines; no connection leaks under stress.
10. **Risks:** SQL dialect differences may require code changes; service availability; CI runtime.
11. **Estimated complexity:** L.
12. **Required external infrastructure:** database servers (CI services).
13. **Exit criteria:** all four engines verified in CI or documented as blocked.
14. **Owner approval gate:** required (CI workflow change).

## 6. Phase 5 - CLI, Package Manager and Distribution (WS-05)

1. **Phase identifier:** C2-P5.
2. **Objective:** establish a trustworthy developer toolchain and distribution path: clean-machine installs, registry protocol design, command status, package trust.
3. **Technical scope:** `cli.rs`, `pkg.rs`, `install/`, `scripts/`, `specifications/package-registry-design.md`, docs.
4. **Exact source areas:** installer scripts, package resolution, publish, help text.
5. **Dependencies:** release artifacts; C2-05-T2 design before T4.
6. **Security considerations:** SR-C2-12, SR-C2-13; checksum vs signature; registry auth and yank semantics.
7. **Expected deliverables:** clean-machine install evidence per OS; approved registry protocol design; CLI status matrix; signing design.
8. **Test strategy:** install on fresh VM/container for each OS; package integrity tests; publish/install round-trip against the local registry.
9. **Acceptance criteria:** a new user can install and run on a clean machine on every released OS; registry design approved.
10. **Risks:** environment availability (BE); registry design depends on owner direction.
11. **Estimated complexity:** L.
12. **Required external infrastructure:** clean VMs/containers per OS.
13. **Exit criteria:** install evidence recorded; design approved.
14. **Owner approval gate:** required.

## 7. Phase 6 - Application Ecosystem (WS-06)

1. **Phase identifier:** C2-P6.
2. **Objective:** demonstrate that complete applications can be built: two web reference apps, desktop adapter decision, mobile progress.
3. **Technical scope:** `examples/`, `nui.rs`, `mobile.rs`, docs.
4. **Exact source areas:** new example projects; NUI adapter; mobile generation.
5. **Dependencies:** Phases 2-4 (auth, DB, verbs).
6. **Security considerations:** reference apps must follow the framework's security guidance (sessions, CSRF, validation); no secrets committed.
7. **Expected deliverables:** enterprise app, e-commerce app, desktop adapter (if toolkit approved), iOS feasibility report, mobile reference app.
8. **Test strategy:** automated smoke tests per app; documented manual walkthroughs.
9. **Acceptance criteria:** each app builds and runs its acceptance scenario on SQLite; all verbs exercised.
10. **Risks:** large scope; environment blockers for iOS/desktop.
11. **Estimated complexity:** XL.
12. **Required external infrastructure:** macOS/Xcode for iOS; Android device for on-device tests.
13. **Exit criteria:** reference apps accepted; blocked targets documented.
14. **Owner approval gate:** required.

## 8. Phase 7 - Release Certification (WS-07)

1. **Phase identifier:** C2-P7.
2. **Objective:** produce a certified, measurable release process.
3. **Technical scope:** CI workflows (owner approval), coverage, signing, benchmarks, fuzzing, platform matrix, docs.
4. **Exact source areas:** `.github/workflows/*`, `scripts/`, `platforms.rs`, release docs.
5. **Dependencies:** all prior phases for the final gate; C2-07-T1/T4 may run earlier.
6. **Security considerations:** SR-C2-13, SR-C2-19, SR-C2-20; signing and provenance.
7. **Expected deliverables:** coverage report with threshold; signed artifacts; release gate automation; benchmark tracking; fuzz job; refreshed matrix.
8. **Test strategy:** the gate itself is tested by a deliberately failing criterion in a dry run; audit and fuzz jobs green.
9. **Acceptance criteria:** release gate blocks on any failure; artifacts independently verifiable; `platforms.rs` matches CI evidence.
10. **Risks:** workflow changes require approval; signing infrastructure choice.
11. **Estimated complexity:** L.
12. **Required external infrastructure:** signing keys/secrets (owner-managed).
13. **Exit criteria:** all gates in `PROGRAMME_C2_ACCEPTANCE_AND_RELEASE_CRITERIA.md` satisfied with evidence.
14. **Owner approval gate:** required.

---

## 9. Parallelisation rules

- WS-04 runs first and alone until C2-04-T2 is green.
- WS-01 and WS-04 may overlap only at C2-01-T2 (needs T5).
- WS-03 can run in parallel with WS-02 once services are approved, but `web.rs`/`nuf.rs` edits belong to WS-02 only.
- WS-07 measurement tasks (coverage) may start at any time; workflow changes wait for approval.
- Never run two phases that edit the same file set concurrently.

## 10. Governance

Each phase follows the eleven-step governance record from the Programme C initiation (scope, baseline, tasks, design, security assessment, focused tests, regression tests, full workspace validation, CI validation, completion report, owner acceptance). No phase is complete because code was written.
