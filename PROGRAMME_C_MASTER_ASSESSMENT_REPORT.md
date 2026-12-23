# Programme C Master Assessment Report

**Programme:** NEXORA Programme C — Production Readiness and Ecosystem Development
**Activity:** Architecture Assessment and Implementation Planning
**Repository:** `C:\xampp\htdocs\nxl` | **GitHub:** `NEXORA-Ecosystem/NEXORA` | **Branch:** `main`
**Baseline HEAD:** `fe5bfd1bf729355328f381b7825aeb88fb530db0` ("Update NEXORA")
**CI baseline:** run `51188526469` on `fe5bfd1` — all 7 jobs SUCCESS (fmt, clippy, dependency-audit, release build, Ubuntu tests, Windows tests, macOS tests)
**Execution mode:** inspection and documentation only. No source, test, dependency, workflow or Git change was made.
**Companion documents:** `PROGRAMME_C_TECHNICAL_ARCHITECTURE_REVIEW.md`, `PROGRAMME_C_IMPLEMENTATION_ROADMAP.md`, `PROGRAMME_C_WORKSTREAM_DEPENDENCY_MATRIX.md`, `PROGRAMME_C_SECURITY_AND_RISK_REGISTER.md`, `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md`, `PROGRAMME_C_PHASE_1_PROPOSAL.md`

Status vocabulary used throughout Programme C (from the assignment): Implemented and verified (IV), Implemented but insufficiently verified (IIV), Partially implemented (PI), Experimental (EX), Unsupported (UN), Parsed but not lowered or executable (PNL), Not implemented (NI), Blocked by environment (BE), Unknown or requiring further investigation (UK).

---

## 1. Purpose and scope

This report establishes the actual implementation state of the NEXORA repository at baseline `fe5bfd1` and initiates Programme C across its seven workstreams (C1 core/runtime/security, C2 NUF web framework, C3 NDB database ecosystem, C4 language specification and conformance, C5 CLI/package management/distribution, C6 application development ecosystem, C7 quality/security/release engineering).

It is an assessment, not a certification. No workstream is declared production-ready, and no previously identified defect is claimed fixed without evidence recorded here.

## 2. Repository baseline

| Item | Value | Classification |
|---|---|---|
| Repository path | `C:\xampp\htdocs\nxl` | IV |
| Branch | `main` | IV |
| HEAD | `fe5bfd1bf729355328f381b7825aeb88fb530db0` | IV |
| Parent | `bfa391a03d1702c83b6eaf560f7b24b6f3446c63` | IV |
| Working tree at Programme C start | 4 modified reports (`CI_REMEDIATION_FINAL_REPORT.md`, `CR7_...`, `CR8_...`, `CR9_...` — uncommitted CR.9 evidence updates; preserved); no staged files; no untracked files | IV |
| Toolchain (local host) | rustc 1.100.0 / cargo 1.100.0; `stable-x86_64-pc-windows-msvc` and `stable-x86_64-pc-windows-gnu` (default) | IV |
| Host platform | Windows x86_64; Node.js v26.13.1; no macOS; no Linux (no WSL distro, no Docker) | IV |
| Latest CI | run `51188526469` on `fe5bfd1`: 7/7 jobs SUCCESS (macOS, Ubuntu, Windows test legs pass) | IV |
| Compiler version | `nxl-compiler 0.1.1`, binary `nxlc` (`compiler/Cargo.toml`) | IV |

No existing file was overwritten; the seven Programme C documents are new files.

## 3. Method and evidence standard

Evidence was taken from actual source files, manifests, workflow files, test files and the public GitHub Actions API only. Directory names, documentation claims, TODO comments and templates were **not** treated as proof of functionality. File sizes, definitions and call sites were inspected directly with read-only tools. Where a behaviour could not be exercised in this environment it is marked IIV, BE or UK rather than IV.

Limits of this assessment: the host is Windows-only; no macOS/Linux/Android device/PostgreSQL/MySQL server is available locally; per-test CI logs require authentication that is not available (see CR.7/CR.8). Test counts come from the actual local workspace run recorded in CR.9 (`1332 passed; 0 failed` over 53 targets) and the CI job conclusions.

## 4. Executive summary

NEXORA at `fe5bfd1` is a **working, test-backed language implementation** with a broad CLI, a real VM, a JavaScript backend, a partially complete WASM backend, a Rust-source native backend, a real axum-based web framework, a multi-driver database layer, an Android mobile toolchain, an LSP server, a debugger, an IDE surface and a substantial documentation set. The 1,332-test workspace suite passes on Windows locally and in CI on Ubuntu, Windows and macOS.

It is **not production-ready**, and the repository itself says so: `IMPLEMENTATION_STATUS.md` records the P30 production release verdict as BLOCKED, `docs/platform-support.md` states non-Windows platforms are "built and tested in CI" but not clean-machine verified, and `platforms.rs` deliberately keeps targets at low tiers without evidence.

The most significant gaps found in this assessment are:

1. **Server security hardening is incomplete.** NUF session tokens are generated with `DefaultHasher` (not a CSPRNG), sessions never expire and are unbounded, no HTTP request body limit is configured anywhere, and the 30-second handler timeout does not cancel the underlying VM work.
2. **Security primitives exist but are unwired.** `security::ssrf_check`, `security::safe_join` and `security::Capabilities` are defined and unit-tested but have no call sites outside `security.rs`, so `std::http` is not SSRF-checked, `std::fs` is not path-confined, and the capability model is not enforced by the VM.
3. **NUF routing covers only GET and POST**, although the module status table claims "Routing (verbs, params, groups) IMPLEMENTED".
4. **Backend parity is deliberately partial.** The VM is authoritative; the JS backend refuses concurrency and C-ABI; the WASM backend rejects many constructs; the Rust backend handles only a limited subset. `docs/platform-support.md` documents this honestly, but no automated parity harness enforces it.
5. **Package management has no live registry** (local/path packages only), and the mobile toolchain supports Android only (`mobile.rs`: `SUPPORTED_TARGETS = ["android"]`); the desktop NUI adapter is explicitly NOT IMPLEMENTED (`nui.rs`).
6. **Cross-platform maturity statements are inconsistent.** `platforms.rs` still reports Linux/macOS/Web/WASM/Android/iOS as Tier 4 with no evidence, while CI has executed the full test suite successfully on Ubuntu and macOS and `release.yml` packages artifacts for Linux/macOS/Windows.

None of these are reasons to doubt the green CI baseline; they are the work Programme C has to close before a production-readiness claim can be made.

## 5. Subsystem inventory (actual source, `compiler/src`)

| Module | Size (bytes) | Role | Classification |
|---|---:|---|---|
| `nir.rs` | 499,107 | NIR definition/lowering infrastructure | IIV |
| `vm.rs` | 163,091 | Bytecode VM, value model, handler execution, step policy | IV |
| `stdlib.rs` | 117,587 | Standard library namespaces (collections, strings, math, env, process, json, time, fs, http, crypto, networking, nuf, db) | IIV |
| `cli.rs` | 117,487 | CLI dispatch, project config, build targets (Js/Vm/Wasm) | IV |
| `backend.rs` | 108,322 | JavaScript codegen + Rust-source native artifact | PI |
| `wasm_backend.rs` | 88,322 | WASM codegen with many explicit `unsupported(...)` rejects | EX |
| `parser.rs` | 70,066 | Parser | IV |
| `pkg.rs` | 65,173 | Package manager: lockfile, SHA-256 integrity, local on-disk registry | PI |
| `ndb.rs` | 63,636 | SQLite/PostgreSQL/MySQL/MariaDB backends, connection pool, migrations | IIV |
| `mobile.rs` | 46,507 | Android project generation and Gradle build | PI |
| `web.rs` | 39,008 | Site manifest, routing, static files, handler context/cache | IIV |
| `nuf.rs` | 33,462 | NUF framework: app, sessions, auth, CSRF, WebSockets, middleware, OpenAPI | IIV |
| `nls.rs` | 31,025 | Language server | IIV |
| `project.rs` | 30,508 | Multi-file project/module loading and compilation | IV |
| `hir.rs` | 30,207 | Semantic analysis / HIR | IIV |
| `html.rs` | 25,130 | Template engine for `.nxlhtml` | IIV |
| `main.rs` | 22,912 | Binary entry point | IV |
| `lexer.rs` | 19,396 | Lexer | IV |
| `dev.rs` | 16,888 | Dev commands | IIV |
| `concurrency.rs` | 15,523 | VM threads/channels/task support | IIV |
| `cabi.rs` | 15,138 | C ABI support | IIV |
| `debugger.rs` | 13,492 | Debugger | IIV |
| `devserver.rs` | 12,400 | Development server | IIV |
| `security.rs` | 11,758 | Crypto, hashing, escaping, redaction, SSRF/path/capability helpers | IIV (helpers unwired) |
| `ffi.rs` | 10,869 | FFI bridge | IIV |
| `handler.rs` | 10,837 | NXL-authored HTTP handlers | IIV |
| `runtime.rs` | 10,252 | Node.js JS execution | IV |
| `nui.rs` | 9,999 | Universal UI | PI (desktop adapter NI) |
| `repl.rs` | 9,027 | REPL | IV |
| `ast.rs` | 8,681 | AST | IV |
| `diagnostic.rs` | 7,423 | Diagnostics | IV |
| `perf.rs` | 5,591 | Perf helpers | IIV |
| `platforms.rs` | 5,374 | Platform tier policy | IV (matrix stale) |
| `ide.rs` | 4,495 | IDE surface | IIV |
| `source.rs` | 1,544 | Source files/spans | IV |
| `lib.rs` | 1,022 | Module wiring | IV |

Test inventory: 50 integration-test files plus a lib unit-test module; largest are `compiler_tests.rs` (184 KB), `language_frontend_tests.rs` (72 KB), `generics_tests.rs` (31 KB), `type_system_baseline_tests.rs` (30 KB), `module_3_0_gate2_tests.rs` (28 KB), `release_tests.rs` (27 KB). Workspace run: 53 targets, 1,332 passed, 0 failed, 0 ignored (CR.9, Windows MSVC).

Documentation inventory: 74 root Markdown files (including all CI-remediation reports and the Programme B reports), 34 files under `docs/`, and a `specifications/` directory containing the language specification, language constitution, conformance matrix, EBNF grammar and system design documents.

Examples: 11 example projects (`hello`, `collections`, `json`, `maps`, `database`, `http_response`, `ffi`, `blog`, `api`, `task-management-api`) - small to medium, none mobile or desktop.

## 6. Workstream assessments

### C1 - Core language, runtime and security

- **Pipeline:** `lib.rs` wires lexer -> parser -> HIR -> NIR (`compile_to_nir`), then `vm::compile/execute` (`vm.rs:875`, `vm.rs:3775`) or `backend::compile_js_module` (`backend.rs:30`) or `wasm_backend::compile_wasm_module` (`wasm_backend.rs:57`) or `backend::compile_native` (`backend.rs:46`, Rust source emission). **IV** for the pipeline's existence.
- **VM:** authoritative runtime; value model at `vm.rs:1950`; handler execution `vm.rs:3818`; step policy for the debugger `vm.rs:3848`. **IIV** - correctness is backed by the workspace suite, but no formal resource-limit accounting was found.
- **JS backend:** full-file and multi-file codegen; refuses async (`NXL2007`) and C-ABI extern calls with explicit diagnostics (`backend.rs:933`). **PI** by design.
- **WASM backend:** dozens of explicit `unsupported(...)` rejections across instructions (`wasm_backend.rs`, e.g. lines 387, 611-1064, 2000+). **EX**.
- **Native backend:** emits Rust source; `docs/platform-support.md` records "straight-line only", classes/methods/loops refused. **PI**.
- **Modules:** `project.rs` implements `parse_imports`, `module_file`, `load_project`, `compile_project` and cycle detection; diamond-import and circular-import tests exist in `language_frontend_tests.rs`. **IV**.
- **Execution isolation:** `security.rs` defines a `Capabilities` model (`security.rs:246`) but it has **no call sites** outside `security.rs`; the VM does not enforce capabilities. The VM's stdlib exposes `process`, `fs`, `env` and raw sockets by design. **PI** - isolation is a design primitive, not an enforced runtime property.
- **Cross-platform consistency:** VM tests pass on all three CI OSes; JS depends on Node availability. **IIV**.

Reassessment of the previously identified NUF/runtime risks (verified against current source, not assumed):

| # | Previous risk | Current evidence | Reassessment |
|---|---|---|---|
| 1 | Handler path traversal / symlink escape | `SiteContext::resolve_handler_path` rejects absolute paths and `..`, canonicalizes root and candidate, requires `starts_with(root)` (`web.rs:605-618`); dedicated symlink-escape test at `web.rs:1014` | **Addressed** (IV for the helper and its test). Residual: test is conditional when the OS refuses symlink creation |
| 2 | Unbounded handler cache | `HandlerCache` is a bounded LRU, capacity 128, evicting oldest on insert (`web.rs:563-599`) | **Addressed** (IV) |
| 3 | Missing/insufficient handler timeout | `HANDLER_TIMEOUT = 30s` (`handler.rs:46`) wrapped around `spawn_blocking` via `tokio::time::timeout` (`handler.rs:241-251`) | **Partially addressed** (PI): the timeout returns 504 but cannot cancel the blocking VM task, which keeps running |
| 4 | Resource and request-size limits | No `DefaultBodyLimit` or equivalent anywhere in `compiler/src` (grep) - only axum's implicit default; `std::http` has an 8 MB response cap and 10 s timeout (`stdlib.rs:1546-1550`); connection pool is bounded (`ndb.rs:924+`) | **Open** (PI): explicit server body/timeout limits absent |
| 5 | VM/JavaScript execution parity | JS parity tests in `language_frontend_tests.rs` (`assert_js_parity`) and backend-wiring tests; known deliberate divergences (async, C-ABI) | **Inherently partial** (PI): no automated cross-backend conformance harness |

### C2 - NUF web framework

- Axum/tokio server with route registration (`nuf.rs` `App::get`/`App::post` at 709/718; `web.rs` method routers at 755-817). **IV** for GET/POST.
- **PUT/PATCH/DELETE:** no match anywhere in `compiler/src` (grep) -> **NI**. The module header claims "Routing (verbs, params, groups) IMPLEMENTED" (`nuf.rs:10`), which overstates the current implementation (**documentation mismatch**).
- Middleware: CORS and request logging applied in `App::into_router` (`nuf.rs:806-812`); request logger redacts sensitive headers (`nuf.rs:889-891`). **IV**.
- Sessions: in-memory `Mutex<HashMap>` (`nuf.rs:289-341`), token from `DefaultHasher` over (pid, nanos) (`nuf.rs:299-311`) - **not a CSPRNG**; no expiry, no eviction. **PI** (security-relevant).
- Auth: in-memory `AuthStore`, argon2id hashes, case-insensitive email, password length >= 8 (`nuf.rs:356-431`); CSRF token helpers with constant-time comparison (`nuf.rs:471-483`). **PI** (no persistence).
- WebSockets: `ws_echo_handler` and broadcast upgrade handlers (`nuf.rs:952-969`). **IIV**.
- OpenAPI 3.0 generation and `/openapi.json` (`nuf.rs`, `web.rs:820+`). **IIV** (accuracy not verified here).
- Validation, JSON responses, redirects, cookies, static `public/` serving with canonicalized escape protection (`web.rs:867-883`). **IIV**.
- Body limits/timeouts: absent (`C1` risk 4). **PI**.

### C3 - NDB database ecosystem

- One abstraction with `Driver::{Sqlite, Postgres, Mysql, MariaDb}` (`ndb.rs:178-201`), parameter placeholders per driver (`$n` for Postgres, `?` for the others), identifier quoting differences (`ndb.rs:208-219`).
- Connection backends for all four drivers (`ndb.rs:293-330`), database create/drop, migrations, seeders, and a bounded thread-safe connection pool with exhaustion errors (`ndb.rs:924-1050`), plus a `connect` helper (`ndb.rs:1206+`).
- **Classification:** SQLite **IV** locally (tests in `ndb_tests.rs`, `phase_4r_ndb_sqlite_tests.rs`, P15). PostgreSQL/MySQL/MariaDB **IIV** - driver code exists but this assessment found no evidence of integration tests against live servers in this environment (no server available; CI has no database service containers in `ci.yml`).
- Backup/restore: docs exist (`docs/23-ndb-backup-restore.md`); implementation verification is **UK** in this pass.

### C4 - Language specification and conformance

- Existing spec assets: `specifications/language-specification.md`, `language-constitution.md`, `language-conformance.md` (sections for declarations, statements, expressions, operators, types, modules/stdlib, backends, deliberate deferrals, deviations, re-verification method), `nxl-grammar.ebnf`, plus `docs/04-language-reference.md` ("Language Reference (implemented subset)").
- The conformance matrix already uses a status vocabulary and records deliberate deferrals - a strong foundation. Its rows were not re-verified item by item in this pass; **UK** for per-row accuracy.
- Known inconsistencies to reconcile: `docs/04` is labelled an implemented subset while `specifications/language-specification.md` is the fuller design; backend capabilities differ per target (documented in `docs/platform-support.md`); NUF's header status table overstates HTTP verbs.
- Diagnostic golden tests: `docs/26-diagnostics.md` exists; automated golden test artifacts are **UK** (no `*golden*` files found).

### C5 - CLI, package management and distribution

- CLI command surface (from `cli.rs::help_text`, lines 797-870): `new`, `init`, `run`, `build`, `check`, `dev`, `fmt`, `lint`, `clean`, `test`, `repl`, `debug`, `docs`, `doctor`, `install`, `add`, `remove`, `update`, `audit`, `tree`, `publish`, `db:*` (8), `make:*` (4), `serve`, `bridge`, `ide`, `bench`, `lsp`, `platforms`, `version`, `help`. **IV** that all are dispatched; per-command depth is **IIV**.
- Package manager: manifest/lockfile parse+serialize, dependency resolution, SHA-256 integrity (`pkg.rs:950-957`), local on-disk registry with `index.json` and per-version `checksums.sha256` (`pkg.rs:1038-1146`). Live registry **NI** (`pkg.rs:20`, `pkg.rs:763`).
- Distribution: `install/unix/install.sh`, `install/windows-x64/install.ps1`/`install.bat`, `scripts/package-release.ps1`/`.sh`, `scripts/verify-install.*`; `release.yml` builds per native runner for linux-x64/arm64(experimental), macos-arm64/x64, windows-x64, verifies the archive like a new user and publishes with SHA-256 sums.
- Clean-machine installation: **NI/BE** - `docs/platform-support.md` explicitly says no platform has been installed on a clean machine.

### C6 - Application development ecosystem

| Target | Current evidence | Classification |
|---|---|---|
| Web applications / REST APIs | Examples `blog`, `api`, `task-management-api`; NUF server; `docs/20-web-applications.md` | PI |
| Enterprise applications | Same NUF+NDB foundations; no RBAC storage, no reference app | PI |
| E-commerce applications | No example or payments subsystem found | NI |
| Android applications | `mobile.rs` generates Gradle project, builds debug/release APK; on-device launch not verified (`docs/platform-support.md:75`) | PI |
| iOS applications | `SUPPORTED_TARGETS = ["android"]` (`mobile.rs:34`); no Xcode/Swift generation | NI |
| Cross-platform mobile | Shared logic possible via project modules, but only Android target exists | NI |
| Desktop applications | `nui.rs:21` "Desktop adapter | NOT IMPLEMENTED"; no egui/tauri/webview dependency | NI |

### C7 - Quality, security and release engineering

- CI (`ci.yml`): fmt, clippy `-D warnings`, test matrix (Ubuntu/Windows/macOS), dependency audit, release build on Ubuntu. **IV** and green on `fe5bfd1`.
- Release (`release.yml`): multi-OS packaging, installer lint/parse checks, artifact self-verification, SHA-256 sums and manifest, GitHub release publish. **IIV** (no clean-machine test; signing beyond SHA-256 not found).
- Dependency security: `cargo audit` in CI and locally; lockfile has 230 dependencies with no current advisories (CR.1/CR.6 evidence). **IV** at the advisory level.
- Static analysis: clippy only. No `cargo-deny`, no Miri, no sanitizers found. **PI**.
- Coverage: no coverage tooling or threshold found. **NI**.
- Performance testing: `perf.rs` helpers and a `bench` CLI command; no CI benchmark job. **PI**.
- Security testing: `security_tests.rs` unit-tests the primitives; `fuzz_tests.rs` exists (5.5 KB); no fuzzing run in CI. **PI**.
- Documentation: extensive but partially stale (see C4/C5); `PRODUCTION_READINESS.md` and `IMPLEMENTATION_STATUS.md` need reconciliation with current CI.
- Versioning: `0.1.1` in `Cargo.toml`; no compatibility policy document found. **NI**.
- Release signing/integrity: SHA-256 checksums only; no GPG/cosign/Sigstore evidence. **PI**.

## 7. Cross-cutting findings

1. **Unwired security primitives** (`ssrf_check`, `safe_join`, `Capabilities`): defined and tested in `security.rs`, zero external call sites. Highest-leverage security gap.
2. **In-memory server state**: sessions and users live only in process memory (`nuf.rs`), with weak session token generation and no expiry.
3. **No explicit request limits**: body-size and non-handler timeouts are missing; the handler timeout does not stop execution.
4. **HTTP verb coverage**: NUF/web implement GET/POST only.
5. **Backend parity is manual**: VM is authoritative; each backend has documented refusals; no automated parity harness.
6. **No live package registry**; local directory registry only.
6. **Platform evidence drift**: `platforms.rs` says Tier 4 for Linux/macOS/WASM while CI tests Linux/macOS and `release.yml` packages them; the honest matrix needs updating with recorded evidence.
7. **Mobile limited to Android**; desktop UI adapter missing; iOS absent.
8. **Release certification absent**: no coverage, signing, clean-machine test, or formal acceptance criteria (the last is what `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md` starts to define).

## 8. Reassessment against the existing audits

The repository contains several prior audit artifacts (`AUDIT_REPORT.md`, `PROGRAMME_B_PHASE_4_AUDIT_REPORT.md`, `SECURITY_AUDIT_REPORT.md`, `docs/architecture-audit-and-plan.md`, `PRODUCTION_READINESS.md` with an "Open production-readiness defects" section, `IMPLEMENTATION_STATUS.md` with P30 verdict BLOCKED). This assessment independently verified the five named NUF/runtime risks (section 6, C1) rather than assuming their state. Other audit findings are carried into the Programme C risk register with their current verification status; those not re-verified in this pass are marked UK and must be checked during their workstream phase.

## 9. Programme C priorities at a glance

- **P0 (critical security/correctness):** session token CSPRNG; session expiry/bounding; request body limit; wire SSRF/path/capability checks.
- **P1 (essential production-readiness):** handler cancellation semantics; HTTP verbs PUT/PATCH/DELETE; session/auth persistence; TLS client; parity conformance harness; authoritative spec reconciliation; clean-machine install tests; coverage measurement; release-signing policy; live-registry contract.
- **P2 (important ecosystem):** WASM completion for the supported subset; desktop adapter; iOS target; NDB live-server integration tests; reference applications; CI wasm/benchmark/fuzz jobs.
- **P3 (enhancement):** platform matrix refresh, docs quality, cache/queue persistence, MariaDB differentiation polish.

Full task breakdown with IDs, dependencies and acceptance criteria: `PROGRAMME_C_IMPLEMENTATION_ROADMAP.md`; dependency ordering: `PROGRAMME_C_WORKSTREAM_DEPENDENCY_MATRIX.md`; risks: `PROGRAMME_C_SECURITY_AND_RISK_REGISTER.md`; gates: `PROGRAMME_C_ACCEPTANCE_AND_RELEASE_CRITERIA.md`; first phase: `PROGRAMME_C_PHASE_1_PROPOSAL.md`.

## 10. Governance

Each Programme C phase requires owner approval, a baseline record, focused and regression tests, full workspace validation, CI validation, a completion report and explicit owner acceptance. This assessment stops here: **no C1 implementation or later phase has been started**, and no implementation authority was granted by the initiating prompt.

## 11. Limitations

- No macOS/Linux/Android device/PostgreSQL/MySQL environment locally; those items are BE or rely on CI job-level evidence.
- Per-test CI logs are not retrievable without authentication (CR.7/CR.8).
- Large modules (`nir.rs` 499 KB, `vm.rs` 163 KB) were assessed by structure, definitions and test evidence rather than exhaustive line-by-line review; deep reviews belong to their workstream phases.
- The conformance matrix rows and standalone specification documents were not re-verified item by item (UK).

## 12. Owner decision

Programme C requires explicit owner approval before any implementation. Recommended first phase: `PROGRAMME_C_PHASE_1_PROPOSAL.md` (runtime and web-security hardening). No approval is assumed; no code has been changed.
