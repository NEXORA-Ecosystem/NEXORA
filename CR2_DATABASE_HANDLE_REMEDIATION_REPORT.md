# CR2 Database Handle Remediation Report

## Baseline / scope
- Baseline HEAD: `14bab338a010fad926d26e3724db26440e9c5a80`. CR.2 fix already present in baseline commit (`compiler/src/stdlib.rs`). No source changes during CR.4/CR.5.

## Reported CI symptom (programme context)
- Ubuntu `programme_b_p15_tests`: `create_insert_and_query_round_trip` -> `NXL9001: runtime error: unknown database handle 4`; `close_reports_whether_the_handle_was_open` expected `["true","false"]` got `["true","true"]`.

## Root-cause hypothesis (evidence-consistent)
- Process-wide DB handle registry (`static DB_HANDLES: OnceLock<Mutex<BTreeMap<i64, Database>>>`) previously allocated by max-key+1; ID reuse after close can make stale/reused handles appear valid under interleaved execution.
- Fix in baseline: monotonic process-wide atomic handle source (`static NEXT_DB_HANDLE: AtomicI64 = AtomicI64::new(1); fetch_add(1, Ordering::Relaxed)`), IDs never reused.

## Verification (CR.4/CR.5, Windows MSVC stable, compiler dir)
- CR.4 focused: `cargo +stable-x86_64-pc-windows-msvc test --test programme_b_p15_tests -- --nocapture` EXIT 0, `16 passed; 0 failed` (`cr4_p15.log`).
- CR.4 serialized: `cargo +stable-x86_64-pc-windows-msvc test --test programme_b_p15_tests -- --test-threads=1` EXIT 0, `16 passed; 0 failed` (`cr4_p15_serial.log`).
- CR.5 focused: same command EXIT 0, `16 passed; 0 failed; finished 0.34s` (`cr5_p15.log`).
- CR.5 serialized: same command EXIT 0, `16 passed; 0 failed; finished 0.42s` (`cr5_p15_serial.log`).
- CR.5 full workspace included P15 target: `16 passed; 0 failed` (`cr5_workspace.log`).

## Limits
- Original Ubuntu symptom not reproducible locally on Windows; local evidence is Windows-only.
- No dedicated concurrent stress test added. Handle lifecycle not exhaustively proven beyond executed tests.
- CI test jobs for HEAD `14bab338` failed (all OS) but job logs inaccessible (403); cannot confirm Ubuntu P15 symptom is the CI cause.

## Status
- CR.2 local verification PASS (focused + serialized). Cross-platform CI test status unresolved (logs inaccessible).
