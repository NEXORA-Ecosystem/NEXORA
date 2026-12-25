# Programme C2 Acceptance and Release Criteria

**Programme:** NEXORA Programme C2 | **Baseline:** `b7cd56f` | **Mode:** planning only
Task IDs refer to `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md`. No criterion below is currently certified by this assessment.

---

## 1. Principles

1. Evidence over assertion: every criterion cites a test, artifact, log or measurement.
2. A green CI run is necessary, never sufficient.
3. Backend/platform support is declared per target and proven per target.
4. Unverifiable environments are recorded as BLOCKED, never PASS.
5. Any regression against the accepted baseline (`b7cd56f`, CI run `51411178335`) blocks a phase.

## 2. Mechanical gates (every phase)

| Gate | Command | Pass condition |
|---|---|---|
| Formatting | `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | exit 0 |
| Lints | `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings` | exit 0 |
| Audit | `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` | exit 0, no advisories |
| Focused tests | Phase-specific targets | all pass |
| Full workspace | `cargo +stable-x86_64-pc-windows-msvc test --workspace --no-fail-fast` | 0 failed (baseline 53 targets, 1,365 tests) |
| Release build | `cargo +stable-x86_64-pc-windows-msvc build --release` | exit 0 |
| CI | GitHub Actions on the pushed commit | all 7 jobs green |

No skipped, ignored or tolerated failure introduced by the phase.

## 3. Workstream acceptance criteria

### WS-04 Specification and Conformance
- A4.1 One authoritative spec with explicit implemented/design split; no conflicting claims across `docs/04`, `specifications/`, README.
- A4.2 Every conformance-matrix row maps to an executable test; an unlisted row fails the gate.
- A4.3 Every diagnostic code has a golden test.
- A4.4 A versioned language compatibility policy exists.
- A4.5 The backend capability matrix is generated data, published and consumed by the parity harness.

### WS-01 Core Runtime
- A1.1 `std::fs` is callable from NXL and confined per FS-1, with end-to-end tests.
- A1.2 The parity harness passes for every declared-supported program on every declared backend.
- A1.3 `std::http` supports HTTPS with certificate verification.
- A1.4 A capability sandbox mode is approved and enforced (or the non-enforcement is explicitly re-accepted by the owner).
- A1.5 A timed-out execution's residual work is bounded and its restoration is directly tested.
- A1.6 A runaway program is stopped by fuel/memory limits rather than the OS.
- A1.7 WASM supports the declared matrix subset.

### WS-02 NUF
- A2.1 GET/POST/PUT/PATCH/DELETE route and dispatch correctly with 405 for absent methods.
- A2.2 Sessions and users persist across restart; cookie attributes verified.
- A2.3 Rate limiting returns 429 under burst with per-key isolation.
- A2.4 Authenticated WebSocket upgrade; backpressure test.
- A2.5 OpenAPI matches actual routes.
- A2.6 Middleware composition is configurable and tested.

### WS-03 NDB
- A3.1 One suite green on SQLite, PostgreSQL, MySQL and MariaDB against live servers.
- A3.2 Pool stress: no leaks; exhaustion is a clean error.
- A3.3 Backup/restore round-trip verified per engine.
- A3.4 Migration audit verified per engine.

### WS-05 Toolchain and Distribution
- A5.1 Clean-machine install verified per released OS with `doctor` and hello-world evidence.
- A5.2 Registry protocol design approved before implementation.
- A5.3 Every CLI command has an evidence-based status.
- A5.4 Package signing/trust model documented and implemented in the local registry.

### WS-06 Application Ecosystem
- A6.1 Enterprise reference app runs end to end with an automated smoke test.
- A6.2 E-commerce reference app runs with a tested order flow (mock payments).
- A6.3 Desktop adapter decision recorded; a window example runs where a toolkit is approved.
- A6.4 Android on-device launch verified (or BLOCKED recorded).
- A6.5 iOS evidence only from a real macOS/Xcode environment.

### WS-07 Quality and Release
- A7.1 Coverage measured and published; threshold approved.
- A7.2 Release artifacts signed/attested and independently verifiable.
- A7.3 Release gate automation fails a release when any criterion fails.
- A7.4 CI includes WASM build, Windows release build, benchmarks and a fuzz budget (owner approval).
- A7.5 Platform evidence matrix reflects actual CI results.
- A7.6 Documented flaky tests are triaged (fixed or quarantine policy recorded).

## 4. Release tiers

| Tier | Meaning | Required evidence |
|---|---|---|
| T0 Development | In progress | Compiles; unit tests pass |
| T1 Alpha | Early users | Workspace green on Windows + 3-OS CI green; known-limitations doc |
| T2 Beta/RC | External evaluation | All mechanical gates; WS-04 + WS-01 + WS-02 acceptance met; clean-machine install; signed artifacts; no open High risk without owner waiver |
| T3 Production/1.0 | Supported release | Every A-criterion met; targets at Tier 1/2 in `platforms.rs` with all seven evidence bits; compatibility policy; security response process; performance baseline |

**Current determination at `b7cd56f`:** T0 with a green 3-OS CI baseline. The repository's own `IMPLEMENTATION_STATUS.md` records P30 production release as BLOCKED, and clean-machine installation is unverified. Not yet T1 formally (no signed artifacts, no coverage record).

## 5. Evidence record format

```
Baseline: <commit>
Environment: <OS/toolchain/versions>
Commands + exit codes: <exact>
Test counts: <targets/passed/failed/ignored>
CI run: <id + conclusion>
Risks closed/opened: <SR-C2 IDs>
Blocked items: <what and why>
Owner acceptance: <pending/approved by ...>
```

## 6. Definition of Done (per phase)

All eleven governance items: defined scope, baseline record, implementation tasks, technical design, security assessment, focused tests, regression tests, full workspace validation, CI validation, completion report, explicit owner acceptance.

## 7. Current gap summary against the criteria

| Area | Current state |
|---|---|
| A4.x | Foundation exists (`specifications/`); executable matrix not built |
| A1.x | C1/V1 delivered context propagation, fs/http policy, limits; fs NXL wiring, TLS, sandbox, fuel open |
| A2.x | GET/POST, in-memory auth, no rate limiting, no WS auth |
| A3.x | SQLite verified; network engines unverified |
| A5.x | Clean-machine install unverified; registry local only |
| A6.x | Reference apps absent; desktop/iOS absent; Android on-device unverified |
| A7.x | Coverage, signing, gate automation absent |

## 8. Owner sign-off

The owner approves thresholds, tier claims, waivers and each phase's acceptance. No release claim may exceed the tier supported by the evidence record.
