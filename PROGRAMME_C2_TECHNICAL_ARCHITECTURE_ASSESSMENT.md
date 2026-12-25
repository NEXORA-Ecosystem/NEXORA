# Programme C2 Technical Architecture Assessment

**Programme:** NEXORA Programme C2 | **Baseline:** `b7cd56f` (`main`, clean) | **CI:** run `51411178335` attempt 3 green
**Companion documents:** `PROGRAMME_C2_CURRENT_STATE_AUDIT.md`, `PROGRAMME_C2_IMPLEMENTATION_ROADMAP.md`
**Mode:** read-only assessment; no code change.

---

## 1. Purpose

Assess NEXORA's architecture for coherence, extensibility and readiness to support a growing ecosystem, and identify the bottlenecks, debt and compatibility risks that Programme C2 must address.

## 2. Current architecture in one view

```
.nxl source
  │ lexer.rs
  ▼
tokens ──parser.rs──▶ ast::Program
  │ hir.rs (semantic analysis)
  ▼
HIR ──nir.rs::lower_hir──▶ nir::Module
  │
  ├─ vm.rs::compile/execute ────────────▶ bytecode VM (authoritative semantics)
  ├─ backend.rs::compile_js_module ─────▶ JavaScript ──runtime.rs──▶ Node.js
  ├─ wasm_backend.rs::compile_wasm_module▶ WebAssembly (declared subset only)
  └─ backend.rs::compile_native ────────▶ Rust source (limited subset)

Multi-file entry: project.rs (discovery, ordering, cycle detection) → one nir::Module
Web entry: web.rs (manifest, routes, static, handlers) + nuf.rs (app, auth, sessions, ws)
DB entry: ndb.rs (SQLite/PostgreSQL/MySQL/MariaDB, pool, migrations)
```

## 3. Architectural strengths

1. **Single semantic authority.** One NIR and one VM define behaviour; the three other emitters are subordinate. This is the correct shape for a multi-target language.
2. **Clean front-end layering.** Lexer, parser, AST, HIR and NIR are separate modules with stable boundaries, enabling independent testing (`nir_validation_tests`, `type_system_baseline_tests`, `generics_tests`).
3. **Loud refusals.** The JS, WASM and native backends return explicit diagnostics for unsupported constructs instead of emitting wrong code (e.g. `backend.rs:933` for C-ABI in JS; `wasm_backend.rs` `unsupported(...)`).
4. **Real multi-file project system.** `project.rs` handles imports, qualified names, dependency ordering and cycles.
5. **Self-contained standard library.** 13+ namespaces, no external service requirement for most operations, SHA-256 implemented offline for package integrity.
6. **Genuine web stack.** Axum-based server with handlers as NXL programs, bounded LRU handler cache, confined handler paths, per-request VM, CSPRNG sessions with TTL (post-C1).
7. **Four-engine data layer behind one builder.** Per-driver SQL differences isolated in small functions (`ndb.rs:178-219`).
8. **Evidence-gated platform policy.** `platforms.rs` refuses Tier 1 without all seven evidence bits.
9. **Strong test culture.** 53 targets / 1,365 tests locally, and a 3-OS CI matrix that is green on the current commit.

## 4. Architectural weaknesses and technical debt

| # | Weakness | Evidence | Consequence | Workstream |
|---|---|---|---|---|
| W1 | `nir.rs` is 499 KB - a monolith mixing IR types, lowering and validation | `compiler/src/nir.rs` | Hard to navigate, review and extend; high merge-conflict and regression surface | C2-04 / C2-01 |
| W2 | No executable conformance matrix | `specifications/language-conformance.md` is prose; `docs/04` is a subset | "Implemented" is defined by tests in scattered files; backend divergence is unmeasured | C2-04 |
| W3 | Backend capability sets live in code paths, not data | `backend.rs`, `wasm_backend.rs` refusals | No way to generate parity tests or user-facing support tables from one source | C2-01 |
| W4 | Execution model is OS threads, not a scheduler | `concurrency.rs` module doc; `vm.rs:2712` spawn | Thread costs per task; blocking semantics; non-cancellable work | C2-01 |
| W5 | Resource limits at the HTTP layer only | `nuf.rs`, no VM fuel/memory budget | A malicious NXL program can consume CPU/memory until the response timeout, and beyond it | C2-01 |
| W6 | Capability model unenforced | `security::Capabilities` no call sites | Security posture depends on policy thread-locals, not a sandbox | C2-01 |
| W7 | Server state is in memory | `nuf.rs` session/auth stores | Restart loses users/sessions; no horizontal scaling | C2-02 / C2-03 |
| W8 | HTTP method surface is GET/POST | `web.rs:755-817`, `nuf.rs:709-718` | REST completeness gap; documentation overstates | C2-02 |
| W9 | No live registry | `pkg.rs:20`, `763` | Ecosystem distribution blocked | C2-05 |
| W10 | Mobile is Android-only, desktop absent | `mobile.rs:34`, `nui.rs:21` | Application targets limited | C2-06 |
| W11 | Coverage/signing/reproducibility absent | CI workflows, no coverage config | Release cannot be certified; no evidence of test breadth | C2-07 |
| W12 | Stdlib HTTP is plaintext | `stdlib.rs:1569-1573` | Cannot call modern HTTPS APIs | C2-01 |
| W13 | Documentation and evidence drift | `platforms.rs` tiers vs green CI; `nuf.rs` header; many staging reports | Readers cannot tell current from historical status | C2-04 / C2-07 |

## 5. Extensibility assessment

- **Language extension:** good - new statements/expressions flow through AST -> HIR -> NIR -> VM, and each backend chooses to support or refuse.
- **New backend:** good in principle - the NIR boundary is the contract; the WASM backend demonstrates a fourth emitter, though with a large refusal surface.
- **New stdlib namespace:** good - dispatch is a single match; the JS backend subset requires a parallel implementation (this is the parity pain point).
- **New DB engine:** supported by the driver enum and backend enum but requires touching several per-driver matches; acceptable while the engine list is small.
- **Web framework extension:** fair - NUF is a library of helpers over axum; adding verbs and middleware is localised, but sessions/auth need a storage design.
- **Mobile/desktop:** poor - Android-only generation; no desktop adapter; iOS requires a macOS toolchain.

## 6. Bottlenecks to prioritise

1. **Conformance measurement** (W2/W3): without it, every other claim is anecdotal. It is also the cheapest to start (test-only).
2. **Runtime resource control and isolation** (W4-W6): the largest architectural gap between "working language" and "production runtime".
3. **Server state and HTTP completeness** (W7/W8): blocks serious web applications.
4. **Live database test matrix** (audit section D): the code exists; the verification does not.
5. **Distribution and certification** (W9/W11): gates ecosystem trust.

## 7. Compatibility risks

- Public Rust API of `nxl-compiler` is not versioned (0.1.1) and has no stability policy; modules are `pub`, so refactors can break embedders.
- NXL language has no versioned compatibility rules; behaviour changes (e.g. fs confinement defaults) can break user programs.
- Lockfile and manifest formats exist (`nxl.toml`, `nxl.lock`) without a documented schema version.
- Backend divergence means a program's behaviour can differ by target - a compatibility risk that must be declared per backend rather than discovered.

## 8. Architectural recommendations

1. **Make the capability matrix data, not code** (a declarative table per backend), and generate both the parity tests and the published support matrix from it. (C2-01-T2 / C2-04-T5)
2. **Introduce a conformance harness first**, mapping every spec row to a test with positive/negative/diagnostic cases. (C2-04-T2)
3. **Keep OS threads as the execution primitive for now**, but add cooperative checkpoints/fuel so long-running work is interruptible; do not rewrite the VM scheduler in C2. (C2-01-T5/T6)
4. **Design server state storage before adding more auth features**: SQLite-backed sessions first, then the multi-driver store once NDB has live tests. (C2-02-T2)
5. **Declare backend support per namespace in the standard library** and enforce it with the harness rather than ad-hoc tests.
6. **Treat NIR sizes as debt**: split by concern (types / lowering / validation) in a dedicated refactor phase with conformance protecting behaviour.
7. **Update platform evidence from CI** instead of duplicating status in prose.

## 9. Limitations

- No macOS/Linux host, no database servers, no Android device - those parts are assessed by code and CI conclusions, not local execution.
- Very large modules were assessed structurally and through their public surfaces and tests, not line by line.
- Per-test CI logs require authentication and were unavailable; CI conclusions are job-level.
