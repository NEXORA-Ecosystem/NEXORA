# Production Readiness Matrix

Scope: this matrix covers the NXL language and compiler toolchain (the
`compiler/` crate). NEXORA subsystems that are not part of the compiler are
listed separately at the end; their detailed evidence lives in
`IMPLEMENTATION_STATUS.md`.

Status vocabulary (used exactly, nowhere else in this file):

- **Implemented** — the feature works end-to-end on the authoritative runtime
  and is covered by automated tests.
- **Partially implemented** — a working subset exists and the gaps are listed.
- **Experimental** — works, but the model or its guarantees are still changing.
- **Parsed but not lowered** — the parser accepts the syntax; compilation
  reports `NXL2007` instead of producing semantics.
- **Unsupported** — deliberately refused or absent, with an explicit
  diagnostic where a source form exists.
- **Not implemented** — no parser, lowering or runtime support exists.

Evidence date: 2026-11-09, working tree based on commit `8572d5f` plus the
Module 2.7 changes (WP-A through WP-E).

## Compiler and language

| Area | Status | Evidence | Known gap |
| --- | --- | --- | --- |
| Lexer | Implemented | `lexes_full_operator_set_and_numeric_conventions`, string/interpolation/comment tests, fuzz seeds | Local evidence is Windows-only |
| Parser | Partially implemented | `language_frontend_tests.rs`; documented forms parse, while `?.`, set/tuple literals, tuple/array patterns, `null`, `yield` and `unsafe` are Parsed but not lowered | No multi-error recovery; it stops at the first error |
| Language conformance | Implemented | `specifications/language-conformance.md` classifies every accepted construct; `module_3_1_a5_tests.rs` (30) locks the classification | The classification is only as complete as the grammar; a new construct must be added to the matrix |
| Specification conformance | Implemented | `module_3_1_a7_tests.rs` (14) compiles every example in the language specification, checks the grammar forms and the specified semantics on the VM and the JavaScript backend | The specification, the grammar and the compiler are reconciled; the deviations that were found are listed in the matrix |
| HIR and name resolution | Partially implemented | Project/module tests, duplicate and unknown-declaration tests | No privacy (everything public), no re-exports, module declaration is informational |
| Type checker | Partially implemented | `type_system_baseline_tests.rs` (35, including 13 Module 2.7 tests), `generics_tests.rs` (46), `module_3_1_a4_tests.rs` (26) | No trait objects, no flow-sensitive typing; dynamic values stay gradual |
| Ownership and borrowing | Partially implemented | `ownership_tests.rs` (48), reference-slot tests (WP-A) | Lexical only: no NLL, no lifetime parameters, no alias analysis through aggregates/FFI/shared state; **not a memory-safety proof** |
| Generic constraints | Partially implemented | `where` validation/enforcement tests (WP-C), `module_3_1_a3_tests.rs` (19) | Functions and generic methods only; no associated types, defaults or lifetime bounds; constraints on type declarations are rejected |
| Generic methods | Implemented | `module_3_1_a3_tests.rs` (Module 3.1, A3) | `impl` blocks may declare type parameters or name an instantiation; bodies are erased and every call site instantiates its signature (no monomorphization) |
| Generic calls with a type parameter | Implemented | `module_3_1_a5_tests.rs` (Module 3.1, A5) | A generic function may pass its own type parameter on (`inner<T>(v)`); the inferred spelling cannot carry one |
| NIR and verifier | Partially implemented | `compiler_tests.rs` (351), including hand-built negative verifier tests (WP-D) | Verifier covers control flow, definitions, signatures, operand/result types and handler placement for emitted instruction kinds; it is not a semantic proof |
| VM | Implemented | Language/concurrency/VM suites; authoritative execution path | Native execution is not implemented |
| JavaScript backend | Partially implemented | Phase 1-6 parity tests, stdlib parity tests | VM-only modules (`std.http`, `std.networking`, `std.concurrency`), FFI and async are rejected with `NXL2007` |
| Rust backend | Partially implemented | Backend tests when `rustc` is available | Straight-line code plus `try`/`catch`; most constructs are refused with `NXL2007` |
| Concurrency | Experimental | Phase 5 tests (`spawn`, `await`, channels, task groups) | VM only; cancellation is cooperative, with no preemption and no language-level cancellation token |
| Actors | Experimental | Actor/mailbox tests | No built-in scheduler; methods dispatch synchronously |
| C ABI / FFI | Experimental | `cabi_tests.rs`, `ffi_tests.rs` | VM only; scalar signatures are trusted like native linking; the Python bridge requires Python on `PATH` |
| Standard library | Partially implemented | `stdlib_*` and HTTP tests | `std.strings`, `std.math`, `std.crypto` run on VM and JS; `std.http`, `std.networking`, `std.concurrency` are VM-only; the other `std` modules are internal Rust APIs, not NXL builtins |
| CLI | Implemented | `cli_tests` | Behaviour is covered for the documented commands |
| Formatter | Partially implemented | `cli_cmd_fmt_normalises_trailing_whitespace` | Normalizes whitespace only; it is not a full pretty-printer |
| Linter | Not implemented | `cli_parse_lint` | `lint` delegates to the type checker; there are no lint rules |
| Diagnostics | Partially implemented | Diagnostic-code assertions across suites, `module_3_1_a6_tests.rs` (17) | One primary diagnostic per compilation with an optional help; no multi-error recovery *inside* one file (parse errors in different files are reported together). Unsupported constructs are refused with a diagnostic that names the construct |
| Diagnostic contract | Implemented | `docs/26-diagnostics.md`, `module_3_1_a6_tests.rs` (17) | Every diagnostic carries a stable code, a severity, a message, its file with an exact line and column, an optional help and optional related locations; `--json` always carries every key |
| Privacy | Not implemented | Module/type tests | Every declaration is public |

## Semantic limits

- **Memory safety is not claimed.** The checker reasons about lexical scopes
  and binding names. It does not perform alias analysis through aggregates,
  FFI, or concurrent shared state, and there is no lifetime inference or NLL.
- **Reference slots are declared-type based.** `&T`/`&mut T` round-trip
  through declared reference parameters. A reference passed to an
  unannotated generic parameter, an unresolved dynamic call, or any other
  untrackable slot is rejected with `NXL2017` (direct, generic, method,
  indirect and closure calls).
- **`Option`/`Optional` are annotations only.** The two spellings resolve to
  one canonical structural identity, including when nested and through
  imports, and a declared user type shadows the builtin name. There is no
  construction, pattern, or runtime representation, and `null` is not
  lowered.
- **`where` bounds are checked, not erased.** Bounds must name declared
  traits/interfaces, the constrained name must be declared, and every
  instantiation must have a matching `impl`. Inline `<T: Bound>` bounds are
  rejected with a help that points at `where`.
- **The verifier is conservative.** It checks every instruction kind the
  lowerer emits, rejects impossible names/types and malformed handler
  placement, and deliberately leaves runtime-only failures (for example
  calling a non-callable value, or iterating a non-iterable) to the VM as
  catchable `NXL9001` errors.
- **Unreachable kinds and inert metadata are not verified.** `Instruction`
  variants that the lowerer never constructs are NIR vocabulary for future
  backends: they cannot be reached through `nxlc`, so they carry no verifier
  test. `ConcurrencyMetadata` is derived from emitted instructions and is not
  consulted for semantic checks; `Module::foreign_abis` is empty in the current
  lowerer, and `ForeignCall` operands are checked only when present. The
  hand-built WP-D tests call the verifier directly to cover the emitted kinds
  and their negative cases.

## NEXORA subsystems outside this matrix

| Subsystem | Status | Evidence | Known gap |
| --- | --- | --- | --- |
| NDB | Implemented | Driver/ORM/pool/migration tests | Live multi-driver matrix depends on the environment |
| NUF | Implemented | Auth/CSRF/OpenAPI tests | NXL-authored routes are not implemented |
| NUI | Partially implemented | HTML adapter tests | No desktop/WASM adapter |
| NLS | Partially implemented | Workspace index, find-references, rename tests | No semantic code actions |
| NIDE | Partially implemented | IDE tests | Delegates to the compiler model |
| Package manager (NXP) | Partially implemented | Cache/lock/resolution/audit/workspace tests | No hosted registry or package signing |
| Mobile | Partially implemented | Android build tests | iOS is Not implemented; launching needs a device/emulator |
| Release packaging | Partially implemented | Installer/package scripts | Windows is built locally; Linux/macOS are built in CI |

## Verification snapshot

The Module 2.7 verification run is recorded below. Counts are the exact
`cargo test --workspace` result in this working tree; environment-blocked
tests are reported separately rather than counted as passes.

- Focused WP-A: `generics_tests` 46 passed, `ownership_tests` 48 passed.
- Focused WP-B/WP-C: `type_system_baseline_tests` 35 passed, including 13 new
  `module_2_7_*` tests.
- Focused WP-D: `compiler_tests` 351 passed.
- Full workspace: `cargo test --workspace --no-fail-fast` 1025 passed,
  2 failed, 0 ignored across 37 targets. Both failures are `ffi_tests`
  (`python_bridge_calls_functions`, `guest_error_propagates`) and report
  `'python': program not found`; they are environment-blocked, not code
  regressions. Every other target, including the new WP-A..WP-D tests, passed.
- Formatting: `cargo fmt --all -- --check` exits clean.
- Clippy: `cargo clippy --all-targets -- -D warnings` fails on 86
  **pre-existing** findings under Clippy 1.99 (`src/cli.rs` 52, `src/mobile.rs`
  23, `src/nir.rs` 4, `src/stdlib.rs` 3, `src/wasm_backend.rs` 2, `src/vm.rs` 1).
  Every reported location is on a line this module did not change. The one
  warning the new WP-D `Loop` arm would have added was fixed; the rest are left
  untouched to avoid unrelated changes. Because the library findings stop the
  run, integration-test targets are not reached by this command; a separate
  `cargo clippy --tests` (warnings allowed) reports the same library findings
  plus one pre-existing `expect_err` warning in `compiler_tests.rs`. No warning
  originates in lines added for Module 2.7.

Verdict: the compiler is **not** ready for an NXL 1.0 release candidate. The
blockers remain the full type system, native backends, complete NIR semantics,
a production runtime, a hosted registry, NXL-authored server routes, and
broader NUI adapters. No release tag should be cut until those shrink.

## Open production-readiness defects

Registered rather than fixed, so that they stay visible until they are
addressed by an authorised change.

| # | Defect | Evidence | Assessment and recommended treatment |
| --- | --- | --- | --- |
| PR-1 | The CI Clippy gate is red: `.github/workflows/ci.yml` runs `cargo clippy --all-targets -- -D warnings`, and the tree reports 308 warnings. | 288 are `result_large_err` on `CliError`; the rest are spread over `hir.rs`, `mobile.rs`, `nir.rs`, `project.rs`, `stdlib.rs`, `vm.rs`, `wasm_backend.rs` and two test files. | **Investigated.** `CliError` is 224 bytes (152 before A6), over the lint's 128-byte threshold, so the lint fired before the A-series as well. The threshold cannot be met without changing the type's shape: the realistic options are (a) `CliResult<T> = Result<T, Box<CliError>>`, (b) boxing the string fields, or (c) a targeted `#[allow]` on a deliberate design choice. (a) is the smallest behavioural change — field access auto-derefs, so most call sites and tests are unaffected — but it changes the CLI's public error type and adds one allocation per failure, which is on a cold path. (b) shrinks without an allocation but touches every construction site. (c) is suppression and is explicitly not the answer. Recommendation: (a), as its own change, with the API impact measured and documented. |
| PR-2 | The language specification described `std.list` builtins that do not exist. | A repository-wide search found the claim and nothing else. | **Fixed.** Module 3.1 (B1) removed the `std.list` claim; Programme B P1.1 made the corrected text true rather than merely honest: the specification §16 and `docs/04-language-reference.md` now document the implemented `std.collections` operations, and a second false claim (`std.map` builtins) found in the same sections was removed. P1.2 extended both documents with the implemented map operations, map literals, the `Map<K, V>` type and the `NXL11018` missing-key code. |
| PR-3 | NXL cannot reach the web framework, the database or the HTTP layer from NXL code. | The HTTP Phase 0 audit: the framework, the servers and the drivers are Rust-side; NXL had no request/response types, no maps, no JSON values and no collection operations. | **Open by design.** P1.2 made the source-level map value real (literal, `Map<K, V>` type, operations, key iteration, order-independent equality); P1.3 made JSON values real (`std::json::parse`/`stringify`, with the JSON parser's own defects fixed); P1.4 exposed the NUF request and response values as ordinary maps (`std::nuf::*`), so an NXL program can build and inspect an entire HTTP response; P1.5 exposes the NDB layer as `std::db` (`open`/`query`/`execute`/`script`/`close`), so an NXL program can read and write the project's configured database with rows as ordinary maps. Blocking I/O (the database bridge and the HTTP client) stays VM-only with JavaScript rejected at compile time; the pure data transforms (`std::nuf`, `std::json`) run on both backends. |
| PR-4 | The `http_tests` and `nls_tests` suites are flaky under the parallel workspace run. | Both bind ports; both pass in isolation (16/16, 20/20) and both have failed intermittently in full runs. | **Open.** A scheduling flake, not a code defect; it should be made deterministic (a fixed or ephemeral-port discipline with a retry) so a red full run always means a real failure. |

Two more boundaries are recorded above as scope limits rather than defects:
the Clippy findings predate the A-series, and the two `ffi_tests` failures are
environment-blocked (`python` is not installed on this host) and are reported
as failures, never as passes.
