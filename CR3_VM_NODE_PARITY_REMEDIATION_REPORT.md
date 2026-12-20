# CR3 VM/Node Parity Remediation Report

## Baseline / scope
- Baseline HEAD: `14bab338a010fad926d26e3724db26440e9c5a80`. CR.3 production fix already present in baseline commit (`compiler/src/backend.rs`).
- CR.4 made one owner-approved test-only adjustment in `compiler/tests/language_frontend_tests.rs` (`js_backend_emits_native_for_of_loop`) to align expectation with CR.3 per-loop unique binding names; no production/API/semantic changes.

## Reported CI symptom (programme context)
- Windows `language_frontend_tests` `nested_for_in_loops_match_vm`: VM `["0","1","0","1"]`, Node `["3"]`.

## Root-cause / fix (baseline commit, preserved)
- JS backend lowered `for-in` to native `for (const __nxl_item of __nxl_iter(...))` reusing same binding name; nested loops collided.
- Fix (`compiler/src/backend.rs`): per-loop unique names (`__nxl_seq_<label>`, `__nxl_idx_<label>`, `__nxl_item_<label>`), preserves native for-of lowering and NIR-visible iterable/index slots. VM semantics unchanged.

## CR.4 test adjustment (owner-approved, preserved)
- File: `compiler/tests/language_frontend_tests.rs` (only `js_backend_emits_native_for_of_loop`).
- Purpose preserved: verifies JS backend emits a native `for...of` loop.
- Assertions (not weakened): extracts per-loop item identifier from `for (const __nxl_item_...`; asserts non-empty suffix; derives matching `__nxl_seq_<suffix>`; asserts `let __nxl_seq_<suffix> = __nxl_iter(` exists; asserts `for (const <item_ident> of <seq_ident>) {` exists (suffixes match); retains `!contains("need \`nxl run\`")`.

## Verification
- CR.4 pre-edit frontend: EXIT 101, `129 passed; 1 failed` (`cr4_frontend.log`) ? failing `js_backend_emits_native_for_of_loop` due old hardcoded name.
- CR.4 nested parity: EXIT 0, `1 passed` (`cr4_nested.log`).
- CR.4 post-edit frontend: EXIT 0, `130 passed; 0 failed` (`cr4_frontend_after_edit.log`).
- CR.5 nested parity: EXIT 0, `1 passed; 0 failed; 129 filtered out` (`cr5_nested.log`).
- CR.5 frontend: EXIT 0, `130 passed; 0 failed` (`cr5_frontend.log`).
- CR.5 workspace: `language_frontend_tests` target `130 passed; 0 failed` (`cr5_workspace.log`).

## Status
- Nested VM/Node parity PASS locally. Frontend target PASS locally with approved expectation update. CI all-platform test jobs still failed on remote run `50591012680` (pre-CR.4-test-edit commit) but logs inaccessible (403); cannot claim CI cross-platform resolution.
