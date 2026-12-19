# Production Readiness Matrix

Scope: this matrix covers the NXL language and compiler toolchain (the
`compiler/` crate). NEXORA subsystems that are not part of the compiler are
listed separately at the end; their detailed evidence lives in
`IMPLEMENTATION_STATUS.md`.

Status vocabulary (used exactly, nowhere else in this file):

- **Implemented** â€” the feature works end-to-end on the authoritative runtime
  and is covered by automated tests.
- **Partially implemented** â€” a working subset exists and the gaps are listed.
- **Experimental** â€” works, but the model or its guarantees are still changing.
- **Parsed but not lowered** â€” the parser accepts the syntax; compilation
  reports `NXL2007` instead of producing semantics.
- **Unsupported** â€” deliberately refused or absent, with an explicit
  diagnostic where a source form exists.
- **Not implemented** â€” no parser, lowering or runtime support exists.

Evidence date: 2026-11-09, working tree based on commit `8572d5f` plus the
Module 2.7 changes (WP-A through WP-E).

Latest evidence: see the Programme B Phase 2 quality remediation outcome below
(2026-11-28, HEAD `2203d91`), `PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md`,
`PROGRAMME_B_PHASE_2_VERIFICATION_REPORT.md`, and
`PROGRAMME_B_PHASE_2_QUALITY_REMEDIATION_REPORT.md`, plus the Programme B Phase 3
verification below (2026-11-30, same HEAD) and
`PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`. Phase 2 is accepted with
documented exceptions; Phase 3 implementation and verification are complete but
await a separate owner decision. Neither is a production-readiness declaration.
Earlier closeout and verification entries remain historical; where they
disagree, the recorded acceptance and verification outcomes are current.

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
| NUF | Implemented | Auth/CSRF/OpenAPI tests; Phase 2 handler routes in `compiler/tests/phase_2_handler_tests.rs` (19 tests executed and passed in the 2026-11-27 verification; targeted probes recorded in the verification snapshot) | NXL-authored handler routes are implemented (VM only); page routes remain templates. Several hardening cases remain incompletely tested; see current verification snapshot |
| NUI | Partially implemented | HTML adapter tests | No desktop/WASM adapter |
| NLS | Partially implemented | Workspace index, find-references, rename tests | No semantic code actions |
| NIDE | Partially implemented | IDE tests | Delegates to the compiler model |
| Package manager (NXP) | Partially implemented | Cache/lock/resolution/audit/workspace tests | No hosted registry or package signing |
| Mobile | Partially implemented | Android build tests | iOS is Not implemented; launching needs a device/emulator |
| Release packaging | Partially implemented | Installer/package scripts | Windows is built locally; Linux/macOS are built in CI |

## Programme B Phase 2 closeout (2026-11-26)

Baseline: HEAD `2203d91`, parent `2a7f65b`, clean working tree. Full evidence
and the per-test classification are in `PROGRAMME_B_PHASE_2_CLOSEOUT_REPORT.md`.

- NXL-authored handler routes: implemented in `compiler/src/handler.rs` and
  `web.rs`; 19 tests in `compiler/tests/phase_2_handler_tests.rs` inspected,
  including a database-backed NXL API over real HTTP. **Not executed here.**
- `cargo fmt --all -- --check`: exit 1 (PR-5).
- `cargo clippy --all-targets -- -D warnings`: exit 101, **environment-blocked**
  (`dlltool` cannot create import libraries; no `as.exe` assembler on this
  host). No lint finding was observed, so none is claimed.
- `cargo test --workspace --no-fail-fast`: exit 101, **environment-blocked** at
  the same dependency build; 0 tests executed, 0 passed, 0 failed.
- Toolchain present but off PATH: cargo/rustc 1.100.0; Python 3.15.2; Node 26.13.1.
- Formal acceptance: **not accepted** â€” no owner approval artefact was found.

Incompletely tested (untested risks, not demonstrated defects unless stated):
concurrent handler/cache behaviour, handler-supplied header safety, request
body size, DB errors inside handlers, unknown-route/method mismatch, default
content type, secure headers on handler responses, symlink-style path escape,
cache bounding, and VM-only backend boundaries. Rustfmt failure is a
demonstrated defect (PR-5).

## Verification snapshot

### Programme B Phase 2 verification (2026-11-27, pre-remediation)

This run supersedes the environment-blocked entries in the 2026-11-26 closeout.
It is verification evidence only: Phase 2 acceptance remains **pending owner
approval**, and no release tag or production-ready declaration was made.

- Host: `stable-x86_64-pc-windows-msvc` under `vcvars64.bat`, cargo/rustc 1.100.0.
  The earlier GNU `dlltool`/`as.exe` blocker does not apply to this host path.
- Formatting: `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` exits
  **1** with 11 rustfmt diff sites in `handler.rs`, `lib.rs`, `vm.rs`, `web.rs`
  and `phase_2_handler_tests.rs`. PR-5 remains open; no source or test edit was
  made.
- Phase 2 tests: `cargo +stable-x86_64-pc-windows-msvc test --test
  phase_2_handler_tests` exits **0**: **19 passed, 0 failed, 0 ignored, 0
  measured, 0 filtered**.
- Full workspace: `cargo +stable-x86_64-pc-windows-msvc test --workspace
  --no-fail-fast` exits **0**: **51 result lines, 1,314 passed, 0 failed, 0
  ignored, 0 filtered**; doc-tests 0. `ffi_tests` passes with Python installed.
- Clippy: `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D
  warnings` exits **101** with **296 errors** (280 `result_large_err`, 3
  `too_many_arguments`, 2 `needless_borrow`, 2 `manual_is_multiple_of`, and 9
  single-instance lints). Two findings were in Phase 2 code:
  `src/handler.rs:232:47` (closure) and `src\vm.rs:3823:6` (`execute_handler`),
  both `result_large_err` on a 144-byte `Diagnostic` `Err`. The CI gate was red
  and neither was fixed during verification.
- Targeted probes against real `nxlc serve`: default content type, secure
  headers, 404 for unknown routes, 405 with `allow: POST` for method mismatch,
  refusal of an invalid handler-supplied header value (bare 500; no injected
  header reached the client), 20 concurrent requests all 200, and a 1 MiB
  request body accepted with 204. DB errors inside handlers, symlink-style
  handler path escape, cache bounding/eviction, handler timeout/cancellation,
  and JS/Rust backend parity remain untested risks, not demonstrated
  vulnerabilities.
- Formal acceptance: **pending owner approval**. Tests are green, but the
  formatting and Clippy gates are red.

### Current: Programme B Phase 2 quality remediation outcome (2026-11-28)

Explicit owner authorisation covered PR-5 formatting, the Phase 2 Clippy
findings, backlog classification, and full re-verification. No Git mutation,
release, or formal acceptance occurred.

### Update: Programme B Phase 4R CI/quality traceability (2026-12-16, P4R.6)

This is a traceability reconciliation only. It does **not** declare production
readiness, release readiness, or phase closure.

### Update: Programme B Phase 4R installation/operations + release-doc reconciliation (2026-12-19, P4R.7/P4R.8)

This is a documentation/traceability reconciliation only. It does **not** declare
production readiness, release readiness, Phase 3 acceptance closure, or phase closure.

- **P4R.7 (installation/operations):** source installer/docs/CLI-help command-name and version-stamp drift was reconciled (`nxlc` installed command; source installers stamped `0.1.1`; `nxlc <COMMAND>` help usage). Clean-machine installation and packaged-binary repeatability remain unverified evidence gaps. Packaged `dist/windows-x64/install.ps1` was intentionally left unchanged to avoid checksum/artifact mismatch.
- **P4R.8 (release/doc evidence):** stale root/dist release/readiness snapshots (`RELEASE_NOTES.md`, `FINAL_RELEASE_REPORT.md`, `dist/RELEASE_NOTES.md`, `dist/FINAL_RELEASE_REPORT.md`, `dist/PRODUCTION_READINESS.md`, `dist/INSTALLATION_INSTRUCTIONS.md`) were reconciled to historical/non-certifying status with pointers to authoritative evidence.
- **Acceptance/governance state remains unchanged:** Phase 3 acceptance is recorded but unsigned (owner name/signature/date blank in `PROGRAMME_B_PHASE_3_FORMAL_ACCEPTANCE_CHECKLIST.md`). Phase 4 is not authorised/closed by this update.
- **Evidence boundary:** dirty-worktree gates were green in P4R verification (fmt/clippy exit 0; full workspace 1329 passed, 0 failed). This is not committed-HEAD CI-green evidence until committed and re-verified on that revision.

- **Committed HEAD evidence (historical):** earlier remediation reports recorded
  the Clippy gate as red at/around committed baselines (294 findings / exit 101
  in pre-remediation context). That remains historical committed-state evidence.
- **Current dirty-worktree evidence (this workspace):** Clippy C1-C5 remediation
  and Phase 4R work are present as uncommitted changes. In this dirty worktree,
  the exact CI-equivalent Clippy gate
  cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D warnings
  passed with exit   and no warnings in P4R.4/P4R.5 verification runs, and the
  full workspace tests passed (p4r5_full_workspace.log: 53 blocks, 1329 passed,
  0 failed). These results apply to the dirty worktree, not committed HEAD.
- **CI workflow:** .github/workflows/ci.yml already uses the exact Clippy gate
  (-D warnings), --workspace --no-fail-fast tests, and a no-fail-fast OS
  matrix. No workflow weakening was made in P4R.6.
- **Local script parity (P4R.6):** scripts/ci.ps1 was reconciled to the CI
  command set (mt --all -- --check, clippy -D warnings,
  	est --workspace --no-fail-fast, release build) and now states it is a
  single-machine mirror (not an OS-matrix substitute).
- **Release packaging scripts:** scripts/package-release.ps1 / .sh already run
  fmt/clippy/tests before packaging by default; -SkipTests remains local-iteration
  only and must not be used as release-grade evidence.

**Interpretation rule:** do not present this dirty-worktree green result as
committed-HEAD or CI-green-for-HEAD evidence until the relevant changes are
committed and verified on that committed revision.

- Formatting: `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` exits
  **0**. PR-5 is fixed by rustfmt-only changes in the five previously listed
  files; no source logic or test logic changed.
- Phase 2 Clippy findings: both `handler.rs:232:47` and `vm.rs:3823:6` are
  fixed by boxing `Diagnostic` in `execute_handler`
  (`Result<VmResult, Box<Diagnostic>>`). No Phase 2 Clippy location remains.
- Phase 2 tests: `cargo +stable-x86_64-pc-windows-msvc test --test
  phase_2_handler_tests` exits **0**: **19 passed, 0 failed, 0 ignored, 0
  measured, 0 filtered**.
- Full workspace: `cargo +stable-x86_64-pc-windows-msvc test --workspace
  --no-fail-fast -- --test-threads=1` exits **0**: **51 result lines, 1,314
  passed, 0 failed, 0 ignored, 0 filtered**; doc-tests 0. Test threads were
  serialized because `p6_rust_tests` stalls when two tests spawn `rustc`
  concurrently on this host; that target passed 6/6 in 73.24 s in isolation.
  No test was skipped. An interrupted build left one corrupt `.pdb`, removed
  before the final run; neither issue is a source regression.
- Clippy (historical snapshot at that time): `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D
  warnings` exited **101** with **294** pre-existing errors (278
  `result_large_err`, 3 `too_many_arguments`, 2 `needless_borrow`, 2
  `manual_is_multiple_of`, and 9 single-instance lints). Dominant files at the
  time: `nir.rs` 59, `parser.rs` 56, `cli.rs` 54, `wasm_backend.rs` 36, `mobile.rs`
  23, `backend.rs` 19. This was a red CI-gate snapshot for that baseline.
- Clippy baseline: a read-only comparison against parent `2a7f65b` produced the
  same **294** findings by file and lint, with zero findings unique to the
  current tree. See `PROGRAMME_B_PHASE_2_CLIPPY_BASELINE_COMPARISON_REPORT.md`.
  This confirms the pre-existing classification but does not waive the backlog.
- Current dirty-worktree update (P4R.6, 2026-12-16): see "Programme B Phase 4R
  CI/quality traceability" above. The exact Clippy gate is green in this
  uncommitted worktree; this is not committed-HEAD evidence.
- Formal acceptance: **approved with documented exceptions** by explicit owner
  decision in `PROGRAMME_B_PHASE_2_OWNER_ACCEPTANCE.md`. Formatting and all test
  gates are green. No release tag, production-readiness claim, or 1.0 readiness
  claim was made. Phase 3 still requires separate written authorisation.

### Programme B Phase 3 verification (2026-11-30)

Explicit owner authorisation on 2026-11-30 permitted execution of
`PROGRAMME_B_PHASE_3_CODING_AGENT_PROMPT.md`. Implementation is confined to
`examples/task-management-api/`, one new integration-test target, example
documentation, the two Phase 3 reports, and this readiness update. No framework
code was changed and HEAD remains `2203d91`.

- CLI/DB: `nxlc db:create`, `db:migrate`, `db:status` and a repeat `db:migrate`
  reported a clean setup, one applied migration in batch 1, and `nothing to
  migrate`. See `PROGRAMME_B_PHASE_3_VERIFICATION_REPORT.md`.
- HTTP/DB integration: `cargo +stable-x86_64-pc-windows-msvc test --test
  phase_3_task_api_tests -- --test-threads=1 --nocapture` exits **0**: **5
  passed, 0 failed, 0 ignored, 0 measured, 0 filtered**. The target exercises
  CRUD, route/query parameters, validation, headers, transactions, migrations
  and persistence after server restarts through the real `nxlc serve` process.
  Two owner-authorised evidence-completion tests additionally verify rollback
  after an injected SQLite failure and structured errors for non-numeric, zero,
  negative and oversized IDs.
- Full workspace: `cargo +stable-x86_64-pc-windows-msvc test --workspace
  --no-fail-fast -- --test-threads=1` exits **0**: **52 result lines, 1,319
  passed, 0 failed, 0 ignored, 0 measured, 0 filtered**. Serialized test threads
  remain a documented host precaution for `p6_rust_tests`; no test was skipped.
- Formatting: `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` exits
  **0** after rustfmt normalisation of the new Phase 3 test file. No unrelated
  source or test logic changed.
- Clippy: `cargo +stable-x86_64-pc-windows-msvc clippy --all-targets -- -D
  warnings` still exits **101** with **294** findings, identical to the
  accepted Phase 2 backlog; no finding references a Phase 3 file. CI remains
  red and this is not a quality waiver.
- Endpoint adjustment: update and delete are exposed as `POST /api/tasks/:id/update`
  and `POST /api/tasks/:id/delete` because the existing router accepts only
  `GET` and `POST`. No router change was made.
- Stop gate: Phase 3 is **not accepted**, Phase 4 has not started, and no
  release, tag, 1.0 readiness claim or closure of the Phase 2 risk register is
  claimed. A separate owner decision is required.

### Historical Module 2.7 verification run (2026-11-09)

Counts are the exact `cargo test --workspace` result in that working tree;
environment-blocked tests are reported separately rather than counted as
passes.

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
a production runtime, a hosted registry, the still-red Clippy gate, the
untested handler-route cases listed above, and broader NUI adapters. The
formatting gate and test gates are green: 19 Phase 2 tests, 5 Phase 3 tests and
1,319 workspace tests passed after Phase 3 verification. Formal Phase 2
acceptance is recorded as approved with documented exceptions; Phase 3
implementation and verification are complete but not accepted. Neither decision
removes these blockers, certifies production readiness, or turns the CI Clippy
gate green. No release tag should be cut until those blockers shrink.

## Open production-readiness defects

Registered rather than fixed, so that they stay visible until they are
addressed by an authorised change.

| # | Defect | Evidence | Assessment and recommended treatment |
| --- | --- | --- | --- |
| PR-1 | Historical (2026-11-28 baseline): the CI Clippy gate was red (`.github/workflows/ci.yml` runs `cargo clippy --all-targets -- -D warnings`; MSVC-host run reported 294 errors). Current dirty worktree (P4R.4/P4R.5/P4R.6 evidence, 2026-12-16): the exact Clippy gate passes with exit `0` and no warnings, and full workspace tests pass (1329/0). Committed HEAD has not been re-verified by this report. | 278 of the historical 294 were `result_large_err`; the two Phase 2 findings were fixed earlier, and remaining findings were remediated in the uncommitted Clippy C1-C5/P4R worktree. | **Historically investigated; remediated in dirty worktree (uncommitted).** Do not claim committed-HEAD CI green until the remediation is committed and re-verified on that revision. The historical shape/options note is retained in earlier reports; this row now tracks traceability state, not an open lint backlog in the current worktree. |
| PR-2 | The language specification described `std.list` builtins that do not exist. | A repository-wide search found the claim and nothing else. | **Fixed.** Module 3.1 (B1) removed the `std.list` claim; Programme B P1.1 made the corrected text true rather than merely honest: the specification Â§16 and `docs/04-language-reference.md` now document the implemented `std.collections` operations, and a second false claim (`std.map` builtins) found in the same sections was removed. P1.2 extended both documents with the implemented map operations, map literals, the `Map<K, V>` type and the `NXL11018` missing-key code. |
| PR-3 | NXL cannot reach the web framework, the database or the HTTP layer from NXL code. | The HTTP Phase 0 audit: the framework, the servers and the drivers are Rust-side; NXL had no request/response types, no maps, no JSON values and no collection operations. | **Open by design.** P1.2 made the source-level map value real (literal, `Map<K, V>` type, operations, key iteration, order-independent equality); P1.3 made JSON values real (`std::json::parse`/`stringify`, with the JSON parser's own defects fixed); P1.4 exposed the NUF request and response values as ordinary maps (`std::nuf::*`), so an NXL program can build and inspect an entire HTTP response; P1.5 exposes the NDB layer as `std::db` (`open`/`query`/`execute`/`script`/`close`), so an NXL program can read and write the project's configured database with rows as ordinary maps. Blocking I/O (the database bridge and the HTTP client) stays VM-only with JavaScript rejected at compile time; the pure data transforms (`std::nuf`, `std::json`) run on both backends. |
| PR-4 | The `http_tests` and `nls_tests` suites are flaky under the parallel workspace run. | Both bind ports; both pass in isolation (16/16, 20/20) and both have failed intermittently in full runs. | **Open.** A scheduling flake, not a code defect; it should be made deterministic (a fixed or ephemeral-port discipline with a retry) so a red full run always means a real failure. |
| PR-5 | Phase 2 source is not rustfmt-clean. | `cargo fmt --all -- --check` exited 1 with diffs in `compiler/src/handler.rs`, `src/lib.rs`, `src/vm.rs`, `src/web.rs` and `compiler/tests/phase_2_handler_tests.rs`. | **Fixed (2026-11-28).** Rustfmt-only remediation applied under explicit authorisation; `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` now exits 0. No source or test logic changed. |

Two more boundaries are recorded above as scope limits rather than defects:
the Clippy findings predate the A-series, and the two `ffi_tests` failures were
environment-blocked in the 2026-11-09 run (`python` was not installed on that
host) and were reported as failures, never as passes. Python 3.15.2 is present
on the current host, and the 2026-11-28 MSVC-host workspace run has a current
result: `ffi_tests` passed.

