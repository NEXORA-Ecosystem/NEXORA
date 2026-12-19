# Testing, Fuzzing, Performance, CI

## Pyramid

- Unit/integration: `compiler/tests/*_tests.rs` (workspace-scale; use `cargo test --workspace` for current counts)
- Compiler acceptance: `compiler/tests/compiler_tests.rs`
- Frontend regression: `compiler/tests/language_frontend_tests.rs`
- Subsystem suites include: `ndb_tests`, `nuf_tests`, `nui_tests`, `nls_tests`, `ffi_tests`, `security_tests`, `platforms_tests`, `debugger_tests`, `ide_tests`, `fuzz_tests`, `perf_tests`, `backend_wiring_tests`, `web_tests`, `phase_2_handler_tests`, `phase_3_task_api_tests`, and Phase 4R evidence suites.
- `backend_wiring_tests` covers CLI-to-subsystem seams: `serve` answering over a real socket, and `db:*` commands against a real SQLite file.
- `web_tests` covers the `[[route]]` manifest/pages: layout wrapping, path parameters, form validation, 404/escaping, over a real socket.

## Fuzzing (P23)

`tests/fuzz_tests.rs` feeds deterministic (seeded LCG) inputs through lexer/parser/compile_to_nir/bytecode decoder/nxl.toml parser/CLI args with `catch_unwind` panic-hunting. Bytecode decoder also tested for roundtrip fidelity and compilation determinism on valid input. Failure policy: any panic is a GitHub CI defect.

## Performance (P24)

`nxl bench` reports indicative medians for: lexer, parser, compile_to_nir, VM loop (100-iter), task spawn/await round-trip (10 pairs), channel send/receive throughput (50 messages), NDB migrate-fresh. See the Performance section above.

## CI

`.github/workflows/ci.yml` runs:
- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings` (exact gate)
- `cargo test --workspace --no-fail-fast` on ubuntu/macos/windows (`fail-fast: false`)
- `cargo build --release` on ubuntu/macos/windows

`.github/workflows/release.yml` builds on tags, hashes artifacts into `SHA256SUMS`, and drafts GitHub notes.

Local mirror: `scripts/ci.ps1` (runs the same command set on the current machine; it cannot mirror the GitHub OS matrix). Run from repo root:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/ci.ps1
```

## Traceability / evidence note

- A green local or CI run is evidence for the tested revision/worktree only.
- Dirty-worktree evidence must not be reported as committed-HEAD evidence.
- Release/readiness claims must cite the exact command, exit code, and artifact/report.
