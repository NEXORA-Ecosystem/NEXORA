# Programme C Implementation Roadmap

**Programme:** NEXORA Programme C | **Baseline:** `fe5bfd1` | **CI:** run `51188526469` green
**Companion documents:** `PROGRAMME_C_MASTER_ASSESSMENT_REPORT.md`, `PROGRAMME_C_WORKSTREAM_DEPENDENCY_MATRIX.md`, `PROGRAMME_C_SECURITY_AND_RISK_REGISTER.md`, `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md`, `PROGRAMME_C_PHASE_1_PROPOSAL.md`
**Mode:** planning only; no task below has been implemented.

Priority: **P0** critical security/correctness, **P1** essential production readiness, **P2** important ecosystem, **P3** enhancement.
State: IV / IIV / PI / EX / UN / PNL / NI / BE / UK (see master report section 2).
Effort: rough engineer-days assuming one senior Rust engineer familiar with the codebase; **not a commitment** and not used for scheduling precision.

---

## 1. Task register

### C1 - Core language, runtime and security

| ID | Pri | State | Required change | Dependencies | Files/modules | Tests / acceptance | Risk | Effort |
|---|---|---|---|---|---|---|---|---|
| C1-01 | P0 | PI | Session tokens must use the CSPRNG (`security::generate_token`), not `DefaultHasher` | - | `nuf.rs` (`SessionStore::token`, 299-311) | Unit: N tokens distinct, hex, 128-bit+; no predictable sequence; existing session tests pass | Low code risk; changes token format | 0.5-1 |
| C1-02 | P0 | NI | Session TTL, idle expiry, bounded capacity with eviction; document cookie flags (HttpOnly/Secure/SameSite) | C1-01 | `nuf.rs` (`SessionStore` 289-341), `web.rs` | Expired session rejected; capacity bound enforced; restart behaviour documented | Medium: semantics choices (TTL values) need owner input | 1-2 |
| C1-03 | P0 | NI (helpers exist) | Wire `ssrf_check` into `std::http` and `safe_join` into `std::fs` operations | - | `stdlib.rs` (http 1540+, fs), `security.rs` | Adversarial tests: private/loopback/metadata hosts rejected; `../` and absolute paths rejected; legitimate cases still work | Medium: could break existing programs using localhost HTTP (tests use local servers) - needs an explicit opt-out policy | 2-3 |
| C1-04 | P1 | NI | Either enforce `Capabilities` in a VM sandbox mode or explicitly document that no capability enforcement exists and remove any implied claim | C1-03 | `vm.rs`, `stdlib.rs`, `security.rs`, docs | Sandbox test: denied capability blocks fs/process/net; default mode unchanged | Medium: language-semantic decision on defaults | 3-5 |
| C1-05 | P1 | NI | Explicit request-body limit and per-route timeout layers on the axum router | - | `web.rs`, `nuf.rs` | Oversized body -> 413; slow route -> timeout response; normal requests unaffected | Low | 1-2 |
| C1-06 | P1 | PI | Bound handler execution: concurrency semaphore + documented non-cancellable semantics, or a killable worker design | C1-05 | `handler.rs` (46, 241-251), `vm.rs` | Timed-out handler releases capacity within a bounded time; load test shows no blocking-thread exhaustion | Medium-high: cancellation design | 3-5 |
| C1-07 | P1 | NI | TLS for `std::http` (native-tls or rustls) or a documented `http_client_tls` feature | - | `stdlib.rs` (1569-1573), `Cargo.toml` | https GET against a test TLS server; no plaintext downgrade | Medium: new dependency (needs owner approval) | 3-5 |
| C1-08 | P1 | NI | Machine-readable backend capability matrix + golden-program parity harness executed on VM/JS/WASM/native | C4-05 | `backend.rs`, `wasm_backend.rs`, `vm.rs`, new test file | Every declared-supported program produces identical output on every declared backend; declared refusals produce the documented diagnostic | Medium | 5-8 |
| C1-09 | P2 | EX | Complete WASM for the declared supported subset | C1-08 | `wasm_backend.rs` | Parity harness green for the WASM subset | Medium | 8-12 |
| C1-10 | P2 | NI | VM memory/step accounting and configurable limits | - | `vm.rs` | A runaway program is stopped by limit, not OOM | Medium | 5-8 |
| C1-11 | P2 | PI | Expand fuzzing (lexer/parser/VM) and run it in CI | C7-06 | `fuzz_tests.rs`, `ci.yml` (owner approval needed) | Corpus runs clean for N minutes in CI | Low | 2-3 |

### C2 - NUF web framework

| ID | Pri | State | Required change | Dependencies | Files/modules | Tests / acceptance | Risk | Effort |
|---|---|---|---|---|---|---|---|---|
| C2-01 | P1 | NI | PUT/PATCH/DELETE routing in `web.rs` and `nuf.rs` | - | `web.rs` (755-817), `nuf.rs` (709-718) | Method-not-allowed only for truly absent methods; route tests per verb; `docs` and status table reconciled | Low-medium: touches route matching | 2-3 |
| C2-02 | P1 | NI | Persistent session/user store (via NDB SQLite) + secure cookie flags | C1-02, C3-01 | `nuf.rs` (289-431), `ndb.rs` | Sessions survive restart; user table persisted; wrong password still rejected | Medium | 3-5 |
| C2-03 | P1 | NI | Rate-limit middleware using `security::RateLimiter` | C1-05 | `nuf.rs`, `security.rs` | 429 after burst; per-key isolation; no effect under limit | Low | 1-2 |
| C2-04 | P1 | NI | Integration tests for the hardened server (traversal, body limit, timeout, session) | C1-01..C1-06 | `web_tests.rs`, `nuf_tests.rs` | Adversarial cases pass on 3 OSes in CI | Low | 2-3 |
| C2-05 | P2 | PI | Formal middleware pipeline with configurable auth guard and CORS origins | - | `nuf.rs` (806-891) | Guard rejects anonymous access; CORS preflight correct | Medium | 2-4 |
| C2-06 | P2 | IIV | WebSocket authentication and backpressure | C2-02 | `nuf.rs` (952-969) | Unauthenticated upgrade rejected; slow consumer does not grow memory unboundedly | Medium | 2-3 |
| C2-07 | P2 | UK | Verify OpenAPI output matches actual routes/methods | C2-01 | `nuf.rs`, `docs` | Generated document validated against a route fixture | Low | 1-2 |
| C2-08 | P3 | PI | Persistent cache/queue backends | C2-02 | `nuf.rs` | Data survives restart; TTL honoured | Medium | 2-4 |

### C3 - NDB database ecosystem

| ID | Pri | State | Required change | Dependencies | Files/modules | Tests / acceptance | Risk | Effort |
|---|---|---|---|---|---|---|---|---|
| C3-01 | P1 | IIV | Live-server integration tests for PostgreSQL/MySQL/MariaDB (CI service containers or a documented local docker script) | owner approval for CI change | `ndb.rs`, `ndb_tests.rs`, `ci.yml` | Same query/migration suite passes against all four drivers | Medium: needs services; SQL dialect differences may surface | 3-5 |
| C3-02 | P1 | IIV | Pool stress and limits tests (concurrency, exhaustion, release on drop/panic) | C3-01 | `ndb.rs` (924-1050), tests | No leaked connections under stress; exhaustion returns a clean error | Low | 1-2 |
| C3-03 | P2 | UK | Verify backup/restore across drivers | C3-01 | `ndb.rs`, `docs/23-ndb-backup-restore.md` | Round-trip restore matches source | Medium | 2-3 |
| C3-04 | P2 | UK | Cross-driver migration audit evidence | C3-01 | `ndb.rs` | Migration audit log consistent per driver | Low | 1-2 |
| C3-05 | P3 | UK | Document type-mapping differences | C3-01 | docs | Matrix of NXL type ↔ engine type | Low | 1 |

### C4 - Language specification and conformance

| ID | Pri | State | Required change | Dependencies | Files/modules | Tests / acceptance | Risk | Effort |
|---|---|---|---|---|---|---|---|---|
| C4-01 | P1 | IIV | Reconcile `specifications/language-specification.md`, `docs/04-language-reference.md` and the conformance matrix into one authoritative source with an explicit implemented/design split | - | `specifications/`, `docs/04` | Every feature listed as implemented has a test reference; no conflicting claims remain | Low | 2-4 |
| C4-02 | P1 | PI | Make `specifications/language-conformance.md` executable: each row maps to an automated test | C4-01 | `specifications/`, new test harness | Matrix coverage report: unlisted-by-test rows fail the gate | Medium | 5-8 |
| C4-03 | P2 | NI | Diagnostic golden tests (code + message stability) | C4-02 | `diagnostic.rs`, tests | Every diagnostic code has at least one golden test | Low | 3-5 |
| C4-04 | P2 | NI | Versioned language compatibility policy | C4-01 | new doc | Breaking-change policy defined and enforced by versioning | Low | 1-2 |
| C4-05 | P2 | NI | Publish the backend capability matrix (from C1-08) as part of the spec | C1-08 | `specifications/` | Matrix generated, not hand-maintained | Low | 1 |

### C5 - CLI, package management and distribution

| ID | Pri | State | Required change | Dependencies | Files/modules | Tests / acceptance | Risk | Effort |
|---|---|---|---|---|---|---|---|---|
| C5-01 | P1 | NI/BE | Clean-machine installation verification per OS (VM or container), documented with evidence | release artifacts; owner-provided environments | `install/`, `scripts/verify-install.*` | Fresh machine installs, `nxlc doctor`, hello world runs | Medium: requires fresh environments | 2-4 |
| C5-02 | P1 | NI | Design the network registry protocol (auth, integrity, mirrors, yank) before implementation | - | `specifications/package-registry-design.md`, `pkg.rs` | Approved design doc; local registry contract preserved | Low (design) | 2-3 |
| C5-03 | P2 | UK | CLI command status matrix (implemented / partial / experimental per command) | - | `cli.rs`, docs | Every `help` command has an evidence-based status | Low | 1-2 |
| C5-04 | P2 | NI | Package signing/trust model beyond SHA-256 | C5-02 | `pkg.rs`, specs | Documented threat model + verification path | Medium | 2-4 |
| C5-05 | P3 | UK | Upgrade/rollback strategy for installed CLI | C5-01 | `install/` | Documented + tested upgrade path | Low | 1-2 |

### C6 - Application development ecosystem

| ID | Pri | State | Required change | Dependencies | Files/modules | Tests / acceptance | Risk | Effort |
|---|---|---|---|---|---|---|---|---|
| C6-01 | P2 | PI | Enterprise reference app A (auth, RBAC, users, dashboard, REST, validation, logging, DB) | C2-02, C2-05, C3-01 | `examples/` (new) | Runs end to end on SQLite; documented walkthrough; automated smoke test | Medium | 8-12 |
| C6-02 | P2 | NI | E-commerce reference app B (catalogue, cart, orders, admin, mock payments) | C6-01 | `examples/` (new) | Transactional order flow tested; no real payment gateway required | Medium | 10-15 |
| C6-03 | P2 | NI | Desktop UI adapter (NUI) - `nui.rs:21` says NOT IMPLEMENTED | owner decision on toolkit | `nui.rs`, `Cargo.toml` | A desktop window example runs on at least one OS | High: new dependency and design decision | 8-12 |
| C6-04 | P2 | NI | iOS target feasibility (requires macOS + Xcode; blocked here) | BE: macOS/Xcode | `mobile.rs` | Xcode project generation + simulator build evidence on macOS | High | 10-20 |
| C6-05 | P3 | BE | Android on-device launch verification | Android device/emulator | `mobile.rs`, docs | APK installed and launched, evidence recorded | Medium | 1-2 |
| C6-06 | P2 | NI | Cross-platform mobile reference app (shared logic; Android build; iOS where available) | C6-04 | `examples/` | Shared-logic test + platform build evidence | High | 8-15 |

### C7 - Quality, security and release engineering

| ID | Pri | State | Required change | Dependencies | Files/modules | Tests / acceptance | Risk | Effort |
|---|---|---|---|---|---|---|---|---|
| C7-01 | P1 | NI | Coverage measurement (tarpaulin/llvm-cov) and an agreed threshold | - | CI, docs | Coverage report published per run; threshold enforced | Low | 1-3 |
| C7-02 | P1 | NI | Release signing and provenance policy (GPG/cosign/Sigstore) | - | `release.yml` (owner approval), docs | Release artifacts verifiable by an independent party | Medium | 2-4 |
| C7-03 | P1 | NI | Release-readiness gate automation per `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md` | C7-01, C5-01 | CI, docs | Gate report generated; a release cannot be cut with a failed gate | Medium | 3-5 |
| C7-04 | P2 | PI | CI expansion: WASM build job, Windows release build, dependency caching, DB service containers | owner approval | `ci.yml` | New jobs green; total runtime reasonable | Low-medium | 1-3 |
| C7-05 | P2 | PI | Benchmark tracking in CI with regression thresholds | C7-04 | `perf.rs`, `ci.yml` | Benchmark history recorded; regression fails or warns per policy | Medium | 2-4 |
| C7-06 | P2 | PI | Fuzz/security testing in CI | C1-11 | `fuzz_tests.rs`, `ci.yml` | Fuzz job green with a time budget | Low | 1-2 |
| C7-07 | P3 | PI | Refresh `platforms.rs` evidence and docs from actual CI results | - | `platforms.rs`, `PRODUCTION_READINESS.md`, `docs/platform-support.md` | Matrix reflects current CI evidence | Low | 1-2 |
| C7-08 | P3 | PI | Documentation reconciliation pass (stale claims, duplicated guides) | C4-01 | `docs/` | No conflicting status claims across README/docs/reports | Low | 2-3 |

## 2. Critical dependencies

1. **C1-01 -> C1-02 -> C2-02** (session security before persistence).
2. **C1-03 -> C1-04** (wire path/SSRF checks before a capability model can make sense).
3. **C1-05 -> C1-06 -> C2-03/C2-04** (limits and timeouts before load/adversarial tests).
4. **C4-05 -> C1-08 -> C1-09** (capability matrix before parity harness before WASM completion).
5. **C3-01 -> C2-02/C3-03/C3-04** (live DB tests before persistence and backup verification).
6. **C2-02/C2-05 -> C6-01 -> C6-02** (framework before reference apps).
7. **C7-01/C5-01 -> C7-03** (coverage and clean-machine evidence before the release gate).

## 3. Dependency-ordered phases

| Phase | Name | Tasks | Exit criteria |
|---|---|---|---|
| 1 | Runtime and web-security hardening | C1-01, C1-02, C1-03, C1-05, C1-06, C2-04 | All P0 security items closed with adversarial tests; full workspace green; CI green |
| 2 | NUF completeness and state | C2-01, C2-02, C2-03, C2-05, C2-06, C2-07 | GET/POST/PUT/PATCH/DELETE routed and tested; sessions persistent with flags |
| 3 | NDB reliability | C3-01, C3-02, C3-04, C3-03 | All four drivers pass the same suite against live servers |
| 4 | Specification and conformance | C4-01, C4-02, C4-05, C1-08, C4-03, C4-04 | Executable matrix green; backend parity harness green |
| 5 | Toolchain and distribution | C5-02, C5-01, C5-03, C5-04, C1-07 | Registry design approved; clean-machine evidence recorded; TLS client working |
| 6 | Application ecosystem | C6-01, C6-02, C6-06, C6-03, C6-04, C6-05 | Reference apps A/B run; mobile/desktop evidence recorded per available environments |
| 7 | Release certification | C7-01..C7-08, C1-09, C1-10, C1-11, C2-08, C3-05, C5-05 | Every acceptance gate in `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md` satisfied with evidence |

Phases 3, 4 and 7's measurement work can be parallelised with Phase 1-2 by different engineers, subject to the dependencies above.

## 4. Parallelisation opportunities

- C3-01 (DB service tests) is independent of the server hardening work but needs owner approval for CI changes.
- C4-01/C4-02 (spec/conformance) can start from the current specification set in parallel with C1.
- C7-01 (coverage) is independent and informs every phase.
- C5-02 (registry design) is a design task that can proceed while implementation phases run.

## 5. Effort assumptions

Estimates assume: the existing test culture continues (focused + regression + full workspace), CI stays 3-OS, no architectural rewrite, and owner decisions (TTL policy, HTTP opt-out policy, desktop toolkit, CI changes) are made promptly. They exclude waiting time for owner approvals and external environments (macOS/Xcode, Android device, database servers).

## 6. Governance

Every phase requires the 11-step governance record defined in the initiating prompt (scope, baseline, tasks, design, security assessment, focused tests, regression tests, full workspace validation, CI validation, completion report, owner acceptance). No phase is complete because code was written. Programme C implementation has not started.
