# MODULE 3.1 — A2 IMPLEMENTATION REPORT

Module: 3.1 (A2) — Canonical Names, Namespaces and Module Resolution
Source programme: `final_prompt.txt` — PROMPT 03 — A2
Status: IMPLEMENTED AND REGRESSED — STOP for approval before any further module
Date: 2026-11-11
Platform: Windows x64 (Rust 1.99.0 / cargo, Node 24.19.0)

## Summary

Implemented the authorised Module 3.1 scope (confirmed by the user as **A2**:
canonical names, namespaces and module resolution) on top of the accepted
Module 3.0 Gate 2 working tree.

Delivered the ten A2 objectives:

1. One authoritative canonical naming model (`module::Type`, `module.Type` and
   `module::Type` spellings converge).
2. Consistent module-qualified declaration resolution.
3. Deterministic imports and aliases.
4. Nested module paths.
5. Cross-module types/functions/impls.
6. Cross-module implementations.
7. No silent type-identity change from shadowing.
8. Useful unknown-name diagnostics.
9. Preserve existing working imports.
10. No second competing resolver.

## Baseline findings (A2 defects found before implementation)

Reproduced with probe projects under `%TEMP%\a2probe`:

- Ambiguous selected imports resolved first-wins.
- Duplicate module aliases resolved first-wins for calls, last-wins for types.
- Missing selected imports shadowed local declarations (missing name was accepted).
- Imported function shadowed local function.
- Imported function used as a phantom nominal type (`let x: add = 1` compiled).
- `::` type annotations were rejected; dotted `impl` targets were rejected.
- Qualified cross-module generic construction (`app.math.Box<Int> { value: 1 }`)
  was rejected as a parse error.
- Cross-module generic alias (`type Pair<T> = Box<T>` imported from another module)
  did not expand.
- Missing-module use sites did not name the expected module file.
- Unknown cross-module function names did not report the declaring module.

## Implemented changes

- `compiler/src/parser.rs`: `::`/`.` path and type separators unified through
  `type_path_separator`; `qualified_type_name` for `impl` targets; qualified
  construction/object literals for member chains (`app.model.Person { .. }`) and
  qualified generic construction (`app.math.Box<Int> { .. }`).
- `compiler/src/hir.rs`: `ModuleContext` carries `declared_types` (project-wide
  nominal types) and `alias_targets` (cross-module transparent aliases);
  type resolution validates annotations against declared types only (no phantom
  types from function imports); alias expansion uses project-wide targets;
  unknown-type diagnostics add candidate help and missing-module help.
- `compiler/src/nir.rs`: type resolution gates nominal lookup on declarations;
  own-module declarations take precedence over selected imports; missing-module
  context and module-level unknown-type/function diagnostics with help; unknown
  bare function diagnostics suggest the declaring module.
- `compiler/src/project.rs`: A2 name-resolution validation (ambiguous selected
  imports, duplicate module aliases, unknown selected names, local-vs-import
  collisions, `module` declaration vs file path); project-wide declared types and
  alias targets passed into HIR contexts; missing-module tracking.
- `compiler/src/diagnostic.rs`: shared `closest_name` helper for "did you mean"
  suggestions.
- `docs/04-language-reference.md`, `specifications/language-specification.md`:
  A2 canonical naming and module-resolution rules added.

## Regression evidence

- New A2 suite `compiler/tests/module_3_1_a2_tests.rs`: **15/15 passed**.
- Preserved Module 3.0 Gate 2 suite: **25/25 passed**.
- `language_frontend_tests`: **129 passed, 0 failed**.
- Full workspace suite: all suites pass except the two known environment-only
  `ffi_tests` failures (`guest_error_propagates`, `python_bridge_calls_functions`
  need `python`, which is not installed on this host) — unchanged from the
  accepted baseline.
- `cargo fmt --check`: exit 0. `cargo build --bin nxlc`: exit 0.
  `cargo clippy --workspace --all-targets`: exit 0 (pre-existing warnings only).

## Preserved state

- No Git staging, committing, pushing or history operations performed.
- `final_prompt.txt` SHA-256 unchanged (`D61FB5FE…B81C8B25`).
- `compiler/tests/module_3_0_gate2_tests.rs` hash unchanged
  (`337A515C…656A6`).
- `compiler/src/vm.rs` hash unchanged (`BC015052…473C`).
- Accepted Module 3.0 working-tree changes remain in the tree, uncommitted.

## Known limitations / unresolved risks

- `python` is not installed in the host environment (pre-existing, blocks two
  ffi tests only).
- Missing-module diagnostics still run through the tolerated-until-use path; the
  expected module file hint is relative to the module root.
- `module`-declaration enforcement now rejects mismatched paths and entry-file
  declarations (new A2 validation).
- Single-file mode has no module registry, so full module paths such as
  `app.math.Box` resolve only in multi-file projects; single-file programs use
  bare names (covered by A2 tests).

## Next step

MODULE 3.1 (A2) COMPLETE — STOP for approval before starting A3 or any later item.

## Acceptance

All A2 objectives implemented, covered by focused regressions, with the accepted
Module 3.0 Gate 2 suite and the language frontend suite re-verified green.
