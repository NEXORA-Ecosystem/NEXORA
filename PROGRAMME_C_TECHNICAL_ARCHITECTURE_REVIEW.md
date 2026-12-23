# Programme C Technical Architecture Review

**Programme:** NEXORA Programme C | **Activity:** Architecture Assessment and Implementation Planning
**Baseline:** `fe5bfd1` | **Repository:** `C:\xampp\htdocs\nxl` | **CI:** run `51188526469` green
**Companion document:** `PROGRAMME_C_MASTER_ASSESSMENT_REPORT.md` (status vocabulary and inventory)
**Mode:** inspection only; no code was modified.

---

## 1. Purpose

This review describes how NEXORA is actually built from its source modules: the data flow, the responsibilities of each layer, the architectural strengths worth preserving, and the technical debt that Programme C must address without redesigning what already works.

## 2. System map

```
.nxl source
   │ lexer.rs
   ▼
tokens ──parser.rs──▶ ast::Program
   │
   │ hir.rs (semantic analysis, name resolution, type checks)
   ▼
HIR ──nir.rs::lower_hir──▶ nir::Module
   │
   ├─ vm.rs::compile/execute ─────────────▶ bytecode VM (authoritative)
   ├─ backend.rs::compile_js_module ──────▶ JavaScript ──runtime.rs──▶ Node.js
   ├─ wasm_backend.rs::compile_wasm_module ▶ WebAssembly (partial)
   └─ backend.rs::compile_native ─────────▶ Rust source (limited subset)
```

Multi-file programs enter through `project.rs`: `load_project` discovers and orders modules (dependencies first, cycles rejected), `compile_project` lowers them into one `nir::Module`, and any backend can then consume that module (`language_frontend_tests.rs` `project_tests` exercises this end to end, including VM/JS parity).

## 3. Front end

- **Lexer** (`lexer.rs`, 19 KB) and **parser** (`parser.rs`, 70 KB) are mature: the grammar is documented in `specifications/nxl-grammar.ebnf` and the parser feeds a compact AST (`ast.rs`, 8.7 KB).
- **HIR/semantic analysis** (`hir.rs`, 30 KB) performs name resolution and type analysis; `lib.rs::compile_to_nir` is the canonical pipeline (lex → parse → analyze → lower).
- **NIR** (`nir.rs`, 499 KB) is by far the largest module: it carries the IR types, lowering from HIR, and validation infrastructure. Its size is the main maintainability concern in the compiler.

Architectural observation: the front end is well separated (source → AST → HIR → NIR → backends), which is what makes four execution paths from one IR possible.

## 4. VM and runtime semantics

`vm.rs` (163 KB) is the authoritative runtime:

- Value model: `vm::Value` (`vm.rs:1950`).
- Compilation: `vm::compile` (`vm.rs:875`).
- Execution entry points: `execute` (`vm.rs:3775`), `execute_program` (`vm.rs:3782`), `execute_handler` (`vm.rs:3818`, used by NUF handlers), and step-wise execution for the debugger (`vm.rs:3848`, `StepPolicy`).
- Concurrency support lives partly in `concurrency.rs` (15.5 KB): VM threads, channels, task handles; `language_frontend_tests` covers actor mailboxes, task identity and channels.

The VM is the semantic reference: the JS, WASM and native backends must match it. That is the right architecture (one authority, several emitters), but it makes an automated parity harness the key missing safety net.

## 5. Backends

| Backend | Entry point | Maturity | Architectural notes |
|---|---|---|---|
| JS | `backend.rs:24` (`compile_js`), `backend.rs:30` (`compile_js_module`) | Partial by design | Native JS control flow (while/for-of with per-loop unique bindings), labelled loops, try/finally. Refuses async (`NXL2007`) and C-ABI extern calls with explicit messages (`backend.rs:933`). Executed via `runtime.rs` (Node subprocess, per-execution unique temp file after CR.9). |
| Native | `backend.rs:46` (`compile_native`) | Partial | Emits Rust source, not machine code; `docs/platform-support.md` records straight-line-only support with classes/methods/loops refused. |
| WASM | `wasm_backend.rs:51`/`57` | Experimental | Many instructions explicitly rejected via `unsupported(...)`; the module is honest about refusal rather than emitting wrong code. |
| VM | `vm.rs` | Implemented and verified | The reference. |

Architectural strength: every backend refuses unimplemented features loudly instead of silently miscompiling. Architectural debt: refusal sets are not centrally declared, so parity gaps live in code paths rather than one machine-readable matrix.

## 6. Project and module system

`project.rs` (30 KB) provides `parse_imports`, `module_file`, `load_project`, `load_project_collecting`, `normalize_path`, `qualify`, `qualify_module_items`, `compile_modules`, `compile_project`, `compile_project_with_modules`, `compile_project_collecting`, `module_index`. Import names are dotted (`app.math`), files are resolved under the project source root, dependency order is enforced, and circular imports produce `NXL2002` ("circular import") - all covered by tests in `language_frontend_tests.rs` (`project_tests`). Cross-module items are qualified (`app$$math$$add` in JS output, tested at line 1172 of the frontend tests).

## 7. Standard library

`stdlib.rs` (117 KB) registers namespaces: collections, strings, math, env, process, json, time, fs, http, crypto, networking, nuf, db (namespace dispatch around `stdlib.rs:2487-2503`).

Notable architectural facts:

- `std::http` is plain HTTP only; `https://` produces an explicit TLS-not-supported error (`stdlib.rs:1569-1573`). It has an 8 MB response cap and a 10 s request timeout (`stdlib.rs:1546-1550`).
- `std::process` can spawn arbitrary programs (`stdlib.rs:718`).
- `std::fs` does not consult `security::safe_join`, and `std::http` does not consult `security::ssrf_check` - neither helper has a call site outside `security.rs` (verified by grep).

## 8. NUF/web server architecture

- `web.rs` (39 KB) owns the site manifest (`nxl.toml` `[web]`/`[[route]]`), route registration on axum, request extraction, static file serving from `public/`, and `SiteContext`.
- `nuf.rs` (33 KB) provides the application layer: `App` with `get`/`post`, CORS/logging middleware, in-memory sessions and users, argon2id auth, CSRF helpers, WebSocket echo/broadcast handlers, OpenAPI generation.
- `handler.rs` (10.8 KB) executes `.nxl` handler programs per request: request → VM map, handler → response map, validated status/body/headers, redacted 500s, 30 s timeout, fresh VM per request.
- `html.rs` (25 KB) renders `.nxlhtml` templates for pages/layouts with escaped bindings.
- `devserver.rs` (12 KB) and `dev.rs` (17 KB) back the development workflow.

Key design properties (verified):

- Handler path resolution canonicalizes and confines to the project root (`web.rs:605-618`), with a symlink-escape regression test (`web.rs:1014`).
- Handler program cache is a bounded LRU of 128 (`web.rs:563-599`), remembering failures too.
- Each request gets a fresh VM (`handler.rs:240`), so there is no shared VM stack between requests.
- Handler timeout is enforced at the response level, but `spawn_blocking` cannot be cancelled (`handler.rs:241-251`): a timed-out handler keeps consuming a blocking thread. With the default 512 blocking threads this is a DoS amplifier, not a correctness bug.
- Sessions and users are process-memory only; session tokens are derived from `DefaultHasher` over (pid, nanos) (`nuf.rs:299-311`) - not a CSPRNG, and no expiry/eviction exists (`nuf.rs:289-341`).

## 9. NDB architecture

`ndb.rs` (63.6 KB) is a single-driver-abstraction design:

- `DatabaseConfig` from `nxl.toml` `[database]`, `Driver::{Sqlite, Postgres, Mysql, MariaDb}` (`ndb.rs:178-201`), per-driver placeholder and identifier syntax (`ndb.rs:208-219`).
- Backend enum with native clients (`rusqlite`, `postgres`, `mysql` crates) (`ndb.rs:293-330`), maintenance connections, create/drop database, migrations, seeders.
- A bounded, thread-safe connection pool with check-out ownership and exhaustion errors (`ndb.rs:924-1050`), `PooledConnection` RAII release (`ndb.rs:1050`).
- Query builder with typed helpers (`ndb.rs:785`, `ndb.rs:920`, `ndb.rs:1715`).

Strength: one query builder, four drivers, explicit per-driver SQL differences. Gap: no live-server integration test evidence for the three network engines in this repository/CI.

## 10. Toolchain, package management and registry

- `cli.rs` (117 KB) is the command dispatcher for the full surface listed in `help_text` (`cli.rs:797-870`), including DB and scaffolding commands, `serve`, `lsp`, `debug`, `bench`, `platforms`, `publish`.
- `pkg.rs` (65 KB): manifest and lockfile (`nxl.lock`) parse/serialize, dependency resolver, SHA-256 source integrity (an offline FIPS 180-4 implementation, `pkg.rs:950-1038`), and a **local directory registry** (`pkg.rs:1038-1146`) holding `index.json`, per-package `package.json`, `source.nxl` and `checksums.sha256`. The module header states the live registry is NOT IMPLEMENTED (`pkg.rs:20`).
- Architectural implication: the package contract (manifest, lockfile, integrity) is already real and exercised by `nxp_tests.rs`/`publish_tests.rs`; only the network registry service is missing. That is the right order of maturity.

## 11. Mobile, UI, FFI

- `mobile.rs` (46.5 KB): Android only (`SUPPORTED_TARGETS = ["android"]`, `mobile.rs:34`). Generates a Gradle project (settings, app build.gradle, resources, `nxl.gradle`), syncs `[mobile]` manifest keys, builds via Gradle wrapper, discovers SDK/JDK, and produces debug/release APKs; `dev_android` installs via adb. Signing is read from environment variables (`NXL_ANDROID_*`). No Xcode/iOS path exists.
- `nui.rs` (10 KB): universal UI with the desktop adapter explicitly NOT IMPLEMENTED (`nui.rs:21`).
- `cabi.rs` (15 KB) and `ffi.rs` (10.9 KB): C ABI and FFI bridge; JS backend cannot link native libraries (`backend.rs:933`), VM can.

## 12. Developer tooling

- `nls.rs` (31 KB) language server over stdio; `nls_tests.rs` (14.6 KB) drives it with a Node smoke script (`scripts/lsp-smoke.js`). One earlier intermittent empty-response failure was never reproduced (CR.4/CR.5).
- `debugger.rs` (13.5 KB) with a step policy surfaced through the VM (`vm.rs:3848`) and the `debug` CLI command.
- `ide.rs` (4.5 KB) declares IDE capabilities; `repl.rs` (9 KB) provides the REPL.

## 13. Security architecture

`security.rs` (11.8 KB) is a well-chosen primitive library: CSPRNG bytes and tokens, argon2id password hashing, constant-time comparison, HTML/JS/URL encoding, `safe_join`, `run_safe`, `ssrf_check`, rate limiter, capability model, secret redaction (including SQL/diagnostic redaction), and secure HTTP headers. It is unit-tested in `security_tests.rs`.

The architecture-level problem is **enforcement**: except for password hashing and redaction (used by NUF/handler), the primitives have no call sites elsewhere. A capability model that nothing consults, an SSRF check that no HTTP client calls, and a path join helper that the filesystem API ignores do not reduce risk in practice. Programme C should treat "wire the primitives" as the highest-leverage security work.

## 14. CI and distribution architecture

- `ci.yml`: fmt, clippy `-D warnings`, 3-OS test matrix with `fail-fast: false`, dependency audit, release build. No caching, no wasm build, no coverage, no benchmarks, no database services.
- `release.yml`: native-runner matrix (linux-x64, linux-arm64 experimental, macos-arm64, macos-x64, windows-x64); installer lint/parse checks; `package-release` scripts (which themselves run fmt, clippy, tests, release build, staging and artifact tests); new-user archive verification (`verify-install`); SHA-256 manifest; GitHub release publication.
- `install/` ships Unix and Windows installers; `scripts/` ships packaging, verification and CI helpers.
- `docs/platform-support.md` is the honest status source (Windows supported; Linux/macOS built and CI-tested but not clean-machine verified; Android APK built but on-device launch unverified).
- `platforms.rs` encodes a tier policy (Tier 1 requires all seven evidence bits) but its default matrix predates recent CI success on Linux/macOS and therefore under-reports current evidence.

## 15. Architectural strengths to preserve

1. Clean front-end layering with a single authoritative VM.
2. Loud refusal instead of silent miscompilation in every backend.
3. Real multi-file project system with cycle detection and qualified cross-module names.
4. A genuinely working web stack (axum) with confined handler paths and a bounded program cache.
5. A four-driver database abstraction with a bounded connection pool.
6. An honest platform-policy module and honest status documentation.
7. Strong test culture: 50 test files, 1,332 passing tests, 3-OS CI.

## 16. Architectural technical debt

| # | Debt | Evidence | Consequence | Workstream |
|---|---|---|---|---|
| A1 | Security primitives unwired | `security.rs` call-site grep | False sense of security; SSRF/path/capability risks in stdlib | C1 |
| A2 | Weak session tokens, unbounded sessions | `nuf.rs:289-341` | Session hijacking, memory growth | C1/C2 |
| A3 | No request body/timeout limits | no `DefaultBodyLimit` in src | DoS exposure | C1/C2 |
| A4 | Handler timeout cannot cancel work | `handler.rs:241-251` | Blocking-thread exhaustion | C1 |
| A5 | GET/POST only | `web.rs:755-817`, `nuf.rs:709-718` | REST API incompleteness vs claims | C2 |
| A6 | In-memory auth/session state | `nuf.rs:356-431` | No persistence across restarts | C2 |
| A7 | HTTP client lacks TLS | `stdlib.rs:1569-1573` | Cannot call real-world HTTPS APIs | C1 |
| A8 | No backend parity harness | manual tests only | Regressions in parity go unnoticed | C1/C4 |
| A9 | No live registry | `pkg.rs:20`, `763` | Ecosystem distribution blocked | C5 |
| A10 | Android-only mobile, no desktop adapter | `mobile.rs:34`, `nui.rs:21` | Limited application targets | C6 |
| A11 | No coverage/signing/clean-machine gates | C7 evidence | Cannot certify releases | C7 |
| A12 | Stale platform matrix vs CI | `platforms.rs` default | Misleading evidence record | C7 (docs) |

## 17. Key architectural decisions and deferrals (as implemented)

- One authoritative VM; backends are best-effort emitters with explicit refusals.
- Handlers are NXL programs executed in a fresh VM per request, compiled once and cached (bounded LRU, failures remembered).
- Database is one abstraction over four SQL engines, with per-driver SQL differences isolated.
- Package integrity is SHA-256; the registry is a directory, not a service, until a network registry is designed.
- Mobile is an Android Gradle project generator; iOS is out of the supported target list.
- Platform claims are evidence-gated by `platforms.rs` policy rather than asserted.

## 18. Recommendations (design level, no code)

1. Make enforcement, not primitives, the C1 deliverable: wire SSRF/path/capability checks into stdlib entry points and add adversarial tests.
2. Replace session token generation with the existing CSPRNG helper and add TTL/eviction before any auth persistence work.
3. Add explicit body/timeout layers at the axum router and a concurrency cap around handler execution.
4. Declare backend feature support in one machine-readable matrix and generate parity tests from it.
5. Keep the local registry contract frozen while designing the network registry protocol.
6. Reconcile platform evidence (CI results) with `platforms.rs` policy inputs instead of duplicating status in docs.
7. Add coverage and artifact-signing gates before any 1.0 claim.

## 19. Limitations

- No macOS/Linux execution locally; no database servers; no Android device.
- Very large modules (`nir.rs`, `vm.rs`, `cli.rs`, `stdlib.rs`) were assessed structurally and through their public surfaces and tests, not line-by-line.
- The conformance matrix and standalone specification documents were not re-verified row by row (UK).
