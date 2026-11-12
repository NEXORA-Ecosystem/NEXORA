# MODULE 3.1 — A-SERIES COMPLETION REPORT

Programme stage: Module 3.1 (A-series) — Language and Static Semantics
Modules: A2, A3, A4, A5, A6, A7 — **6 / 6 formally accepted**
Status: A-SERIES FORMALLY CLOSED — no subsequent module authorised
Date: 2026-11-11
Platform: Windows x64 (Rust 1.99.0 / cargo, Node 24.19.0)

This is the official completion record of the Module 3.1 A-series. It
consolidates the module decisions, the capabilities the series established,
the outstanding limitations, the verification evidence and the environmental
failures that remain open.

## 1. Module decisions

| Module | Subject | Decision | Implementation report |
| --- | --- | --- | --- |
| Module 3.0 Gate 2 | Type identity and name resolution | Accepted (baseline for the series) | `compiler/tests/module_3_0_gate2_tests.rs` |
| A2 | Canonical Names, Namespaces and Module Resolution | Accepted | `MODULE_3_1_A2_IMPLEMENTATION_REPORT.md` |
| A3 | Complete Generic Type System | Accepted | `MODULE_3_1_A3_IMPLEMENTATION_REPORT.md` |
| A4 | Static Type Safety and Semantic Enforcement | Accepted | `MODULE_3_1_A4_IMPLEMENTATION_REPORT.md` |
| A5 | Language Completeness | Accepted | `MODULE_3_1_A5_IMPLEMENTATION_REPORT.md` |
| A6 | Diagnostics and Error Reporting | Accepted | `MODULE_3_1_A6_IMPLEMENTATION_REPORT.md` |
| A7 | Language Specification Conformance | **Formally accepted** | `MODULE_3_1_A7_IMPLEMENTATION_REPORT.md` |

### A7 review decision (as accepted)

| Area | Review decision |
| --- | --- |
| Specification reconciliation | Accepted |
| Grammar reconciliation | Accepted |
| Specification examples | Accepted |
| Deferred-feature classification | Accepted |
| VM/JavaScript runtime parity | Accepted |
| Cross-module identity and resolution | Accepted |
| Automated conformance suite | Accepted |
| Documentation consistency controls | Accepted |

The review singled out the **closure-capture runtime divergence** correction:
the same program had produced `11` on the VM and `101` on the JavaScript
backend, demonstrating that two backends could interpret the same language
construct differently. The positional-destructuring correction and the
reported parity test address that defect, and establish that backend
equivalence is an ongoing engineering requirement rather than a consequence
of successful compilation.

The review also endorsed distinguishing the **`match` statement** from the
**`match` expression**: they are different language capabilities and must not
share one implemented status while only one is supported.

The review endorsed the decision to **leave deferred constructs deferred**:
NEXORA is to have an honest, enforceable language specification rather than a
larger specification promising capabilities the implementation cannot deliver.

## 2. Capabilities the series established

1. **Canonical type and module identity** — one authoritative naming model
   (`module::Type`; `.` and `::` converge), deterministic imports and
   aliases, nested module paths, cross-module types, functions, impls,
   generics and generic methods, and no silent identity change from
   shadowing. *(A2)*
2. **Generic functions, structures, methods and constraints** — explicit and
   inferred type arguments, multiple type parameters, nested generics, trait
   and interface bounds enforced at every instantiation, generic methods on
   generic types, generic aliases, cross-module generics, and one selected
   strategy: **type erasure with signature instantiation** (no
   monomorphisation). *(A3)*
3. **Static argument, assignment and reference checks** — assignment
   compatibility, function/method/closure argument validation, return-type
   validation, struct field and element assignment, generic substitution
   checks, and the interaction of references and ownership with the type
   checks. *(A4)*
4. **A documented inventory of implemented and deferred language constructs** —
   every accepted construct classified with its evidence, the deferrals
   published with their reasons, and the classification locked by a
   conformance suite. *(A5)*
5. **Source-aware diagnostics and a diagnostic code catalogue** — every
   diagnostic names the file it was raised in with an exact line and column,
   carries an optional help and related locations, renders with the position
   and the source excerpt, and has a stable, published code. *(A6)*
6. **Specification, grammar and backend conformance controls** — the
   specification, the grammar and the compiler describe one language; every
   specification example compiles; every grammar form is accepted or refused
   as documented; the VM and the JavaScript backend observe the same results;
   cross-module resolution is consistent. *(A7)*

## 3. Artefacts produced by the series

| Artefact | Purpose |
| --- | --- |
| `specifications/language-conformance.md` | The construct-by-construct inventory, the deliberate deferrals, and the record of the specification deviations closed in A7. |
| `specifications/nxl-grammar.ebnf` | The grammar, reconciled with the parser in A7. |
| `specifications/language-specification.md` | The language specification, corrected in A5–A7 (§12 the type model and strategy, §19.5 static type checking, §22 the conformance status). |
| `docs/26-diagnostics.md` | The diagnostic contract and the catalogue of every diagnostic code. |
| `docs/04-language-reference.md` | The implemented language, phase by phase, with the canonical naming, generics, static checks and diagnostics. |
| `compiler/tests/module_3_1_a{2,3,4,5,6,7}_tests.rs` | The six module regression suites. |
| `MODULE_3_1_A{2,3,4,5,6,7}_IMPLEMENTATION_REPORT.md` | The six module implementation reports. |

## 4. Outstanding limitations

### 4.1 Conformance limitations carried forward (from the A7 review)

| Limitation | Future treatment |
| --- | --- |
| The grammar does not cover the standard-library APIs | Add standard-library conformance coverage in the appropriate programme. |
| The grammar does not cover `impl` where clauses | Extend grammar coverage. |
| The JavaScript parity tests are Node-gated | Ensure Node-enabled CI executes them reliably. |
| The specification narrative is not machine-checked | Consider structured specification metadata and automated validation. |

The review recorded the essential qualification: **passing the A7 suite
establishes conformance for the tested and inventoried surface only**. It does
not establish that every possible program, standard-library operation or
backend behaviour is universally conformant.

### 4.2 Language capabilities that remain deferred

Each is refused with a named diagnostic, and each is listed with its reason
in `specifications/language-conformance.md`: map and set literals, tuple
values and tuple/array patterns, `Option`/`Result` values, `null` and `?.`,
the `new` expression, `yield`, `unsafe`, the bitwise and shift operators,
the `in`, `is` and `..` operators, the `match` expression form, and generic
class construction with type arguments.

### 4.3 Standing limitations

- The ownership checker is lexical: no NLL, no lifetime parameters, no alias
  analysis through aggregates, FFI or concurrent shared state. Passing the
  checks is not a proof of memory safety.
- The type system is gradual at its dynamic boundary (an unannotated
  parameter, an unresolved function value, an unknown receiver type); there
  are no trait objects and no flow-sensitive typing.
- The compiler reports one diagnostic per semantic error; parse errors in
  different files are reported together, but the parser still stops at the
  first syntax error inside one file.
- The Rust backend implements a small straight-line subset; the WebAssembly
  backend a core subset; concurrency, FFI and several `std` modules are
  VM-only.
- The diagnostic severity model has four levels, but the compiler currently
  produces errors only.

## 5. Verification evidence

Recorded at the time of the A-series closure, on the working tree described
below.

| Suite | Result |
| --- | --- |
| `module_3_0_gate2_tests` (Module 3.0 Gate 2) | 25 passed, 0 failed |
| `module_3_1_a2_tests` (A2) | 15 passed, 0 failed |
| `module_3_1_a3_tests` (A3) | 19 passed, 0 failed |
| `module_3_1_a4_tests` (A4) | 28 passed, 0 failed |
| `module_3_1_a5_tests` (A5) | 30 passed, 0 failed |
| `module_3_1_a6_tests` (A6) | 17 passed, 0 failed |
| `module_3_1_a7_tests` (A7) | 14 passed, 0 failed |
| `generics_tests` | 46 passed, 0 failed |
| `language_frontend_tests` | 129 passed, 0 failed |
| `compiler_tests` | 351 passed, 0 failed |
| `nls_tests` | 20 passed, 0 failed |
| Full workspace | **43 suites green**; one target failing (see §6) |

Toolchain gates, all exit 0: `cargo fmt --all -- --check`,
`cargo build --bin nxlc`, `cargo clippy --workspace --all-targets` (the only
warnings are the pre-existing `cli.rs` large-`Err`-variant warnings; no
warning in any file the series changed).

## 6. Outstanding environmental verification failures

**These are not passing tests. They are unresolved environmental gaps and
must remain recorded as such.**

| Test | Cause | Status |
| --- | --- | --- |
| `ffi_tests::guest_error_propagates` | `python` is not installed on this host (`Spawn("'python': program not found")`) | Unresolved — environment-dependent |
| `ffi_tests::python_bridge_calls_functions` | `python` is not installed on this host (`Spawn("'python': program not found")`) | Unresolved — environment-dependent |

Both are pre-existing to the A-series, unrelated to every module in it, and
were failing in the accepted baseline before A2 began. They block the Python
FFI bridge only; the C ABI, the rest of the FFI surface and the rest of the
workspace are green. They should be re-run on a host with Python on `PATH`
and closed there.

## 7. Repository state at closure

- Branch `main`, HEAD `cacef4e58da4246ee0f9cc2aa79bf50b792d8b06`.
- The whole A-series is **uncommitted in the working tree**; no Git staging,
  commit, push, stash, pull, merge, rebase, branch, tag, checkout or reset
  was performed at any point in the series.
- Protected files unchanged: `final_prompt.txt` (SHA-256 `D61FB5FE…`),
  `compiler/tests/module_3_0_gate2_tests.rs` (`337A515C…`),
  `compiler/src/vm.rs` (`BC015052…`).
- The accepted Module 3.0 work and every A2–A7 change remain in the tree,
  to be committed under the programme's own change-control decision.

## 8. Decision on the next stage

The A-series is **formally closed**: A2 through A7 are accepted.

The next logical programme is **Programme B — Compiler, NIR and Runtime
Engineering**, beginning with **B1: NIR Architecture and Completeness**.
**B1 and every other subsequent module remain unauthorised.** This record
closes the A-series; it does not authorise the next one.

## 9. Acceptance

- 6 / 6 modules accepted (A2, A3, A4, A5, A6, A7), each with its own
  implementation report and regression suite.
- 43 workspace suites green; the two Python-dependent FFI failures recorded
  as environmental gaps (§6).
- Formatting, build and Clippy clean.
- The language specification, the grammar, the compiler, the VM and the
  supported backends are held together by an automated conformance suite and
  a published inventory of what is implemented and what is deliberately
  deferred.
