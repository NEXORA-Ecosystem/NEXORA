# Programme C Acceptance and Release Criteria

**Programme:** NEXORA Programme C | **Baseline:** `fe5bfd1` | **Mode:** planning only
This document defines measurable gates. Values marked "proposed" require owner approval; nothing here certifies the current repository.

---

## 1. Purpose

A green CI run is necessary but not sufficient for production readiness. This framework defines what NEXORA must demonstrate - per workstream and per release tier - before any release claim is made, and how the evidence is recorded and independently checked.

## 2. Principles

1. **Evidence over assertion.** Every criterion must reference a test, artifact, log or measurement.
2. **No self-certification.** Passing tests do not imply complete functionality; a feature is "done" only when its conformance case exists and passes.
3. **Honest tiers.** A platform or feature moves up only when its evidence bits are set (the policy already encoded in `platforms.rs`).
4. **Regressions block.** Any decrease in the verified baseline blocks a phase.
5. **Unverifiable environments are recorded as BLOCKED**, never as passed.

## 3. Mechanical quality gates (every phase)

| Gate | Command | Pass condition |
|---|---|---|
| Formatting | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | exit 0 |
| Lints | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | exit 0 |
| Dependencies | `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` | exit 0, no advisories |
| Focused tests | Phase-specific targets | all pass |
| Full workspace | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` | 0 failed (baseline: 53 targets, 1332 tests) |
| Release build | `cargo +stable-x86_64-pc-windows-msvc build --release` | exit 0 |
| CI | GitHub Actions on the pushed commit | all 7 jobs green |

No phase is accepted with a skipped, ignored, or tolerated failing test introduced by that phase.

## 4. Workstream acceptance criteria

### C1 - Core, runtime and security
- A1.1 Session tokens are CSPRNG-generated (test: 10,000 tokens distinct, correct alphabet/length).
- A1.2 Sessions expire (TTL + idle) and the store is bounded; tests for expiry, eviction and rejection.
- A1.3 `std::http` rejects private/loopback/link-local/metadata hosts by default; `std::fs` rejects traversal/symlink escapes; adversarial tests pass on 3 OSes.
- A1.4 Capability enforcement (or an explicit documented non-enforcement statement) exists - owner decision.
- A1.5 The axum router enforces a configured body limit and request timeout; tests for 413 and timeout.
- A1.6 A timed-out handler releases execution capacity within a bounded time under load.
- A1.7 Backend parity harness: every program in the declared capability matrix produces identical output on every backend that declares it supported.

### C2 - NUF
- A2.1 GET, POST, PUT, PATCH, DELETE route and dispatch correctly, including 405 for absent methods.
- A2.2 Sessions/users persist across restart when configured; cookie attributes verified.
- A2.3 Rate limiting returns 429 under burst with per-key isolation.
- A2.4 Adversarial integration tests (traversal, oversized body, slow handler, unauthenticated WebSocket) pass.
- A2.5 OpenAPI output matches actual routes.

### C3 - NDB
- A3.1 The same query/migration/transaction suite passes against SQLite, PostgreSQL, MySQL and MariaDB.
- A3.2 Pool stress test: no leaked connections; exhaustion is a clean error.
- A3.3 Backup/restore round-trip verified per driver.
- A3.4 Migration audit evidence per driver.

### C4 - Specification and conformance
- A4.1 One authoritative specification with an explicit implemented/design split; no conflicting claims.
- A4.2 Every conformance-matrix row maps to an executable test; unlisted rows fail the gate.
- A4.3 Every diagnostic code has a golden test.
- A4.4 A versioned compatibility policy exists.

### C5 - Toolchain and distribution
- A5.1 Fresh-machine installation succeeds per released OS with `doctor` and hello-world evidence.
- A5.2 Registry protocol design approved (auth, integrity, mirrors, yank) before implementation.
- A5.3 Every CLI command has an evidence-based status.
- A5.4 Package trust model documented.

### C6 - Application ecosystem
- A6.1 Enterprise reference app A runs end to end with automated smoke test.
- A6.2 E-commerce reference app B runs with a tested transactional order flow (mock payments).
- A6.3 Desktop adapter produces a running window example on at least one OS (owner toolkit decision).
- A6.4 Android APK launch verified on a device/emulator (or BLOCKED recorded).
- A6.5 iOS evidence only from a real macOS/Xcode environment (otherwise BLOCKED).

### C7 - Quality and release engineering
- A7.1 Coverage measured and published; threshold approved by owner.
- A7.2 Release artifacts are signed/attested and independently verifiable.
- A7.3 Release gate automation fails a release when any criterion fails.
- A7.4 CI includes WASM build, Windows release build, benchmarks and fuzz budget (owner approval for workflow changes).
- A7.5 Platform evidence matrix reflects actual CI results.

## 5. Release tiers and required evidence

| Tier | Meaning | Required evidence |
|---|---|---|
| T0 Development | Work in progress | Compiles; unit tests pass |
| T1 Alpha | Early users | Full workspace green on Windows + CI matrix green; known-limitations doc |
| T2 Beta / RC | External evaluation | All mechanical gates; C1-C4 acceptance criteria met; clean-machine install on every released OS; signed artifacts; no Critical/High open risk in the register without owner waiver |
| T3 Production / 1.0 | Supported release | Every A-criterion in section 4 met; `platforms.rs` targets at Tier 1/2 with all seven evidence bits; compatibility policy published; security response process documented; performance baseline recorded |

**Current determination at `fe5bfd1`:** T0 plus a green CI baseline - the repository's own `IMPLEMENTATION_STATUS.md` records P30 production release as BLOCKED and `docs/platform-support.md` states no clean-machine test has been done. NEXORA is not at T1 formally (no signed artifacts, no coverage record) though the test suite is strong.

## 6. Evidence record format

Every phase must append to its completion report:

```
Baseline: <commit>
Environment: <OS/toolchain/versions>
Commands + exit codes: <exact>
Test counts: <targets/passed/failed/ignored>
CI run: <run id + conclusion>
Risks closed/opened: <register IDs>
Blocked items: <what and why>
Owner acceptance: <pending/approved by ...>
```

## 7. Definition of Done (per phase)

A phase is Done only when all eleven governance items from the Programme C initiation are satisfied: defined scope, baseline record, implementation tasks, technical design, security assessment, focused tests, regression tests, full workspace validation, CI validation, completion report, explicit owner acceptance.

## 8. Performance acceptance

- Benchmark baseline recorded (VM and JS backends) and tracked in CI.
- Proposed (owner to approve): no >10% regression on tracked benchmarks without an owner waiver.
- No acceptance claim for performance without measured numbers on named hardware; noisy shared runners must be treated as trend-only.

## 9. Documentation acceptance

- Every released feature documented in one authoritative place.
- No document claims a capability that the implementation lacks (the NUF verbs claim is the current example).
- `PRODUCTION_READINESS.md`, `IMPLEMENTATION_STATUS.md`, `platforms.rs` and `docs/platform-support.md` agree with actual CI evidence.

## 10. Security acceptance

- No open Critical risk; no open High risk without a written owner waiver.
- `cargo audit` clean at release time.
- Adversarial tests for the server and stdlib pass in CI.
- Secret handling: no secrets in the repository; redaction tests pass (already present in `security_tests.rs`).
- Release integrity: checksums + signing/attestation verified by an independent procedure.

## 11. Certification record

A release is certified only by a signed record in the release notes containing: commit, CI run IDs, coverage, benchmark summary, risk register snapshot, blocked environments, waivers (with owner name), and the tier claimed. Template fields mirror section 6.

## 12. Current gaps against the criteria

| Criterion | Current state |
|---|---|
| A1.x | Not met (Phases 1-2 pending) |
| A2.x | Partially met (GET/POST, in-memory sessions) |
| A3.x | Partially met (SQLite verified; network drivers unverified) |
| A4.x | Foundation exists (`specifications/`), executable matrix not met |
| A5.x | Clean-machine test not done; registry design not approved |
| A6.x | Reference apps absent; desktop/iOS absent |
| A7.x | Coverage/signing/gate automation absent |

## 13. Owner sign-off

The owner approves: proposed thresholds, tier claims, waivers, and each phase's acceptance. No release claim may exceed the tier supported by the evidence record.
