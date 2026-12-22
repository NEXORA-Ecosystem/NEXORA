# CR1 Dependency Security Report

## Baseline / evidence source
- Baseline HEAD: `14bab338a010fad926d26e3724db26440e9c5a80` (main). CR.1 dependency/lockfile changes are already present in baseline commit; no dependency changes made during CR.4/CR.5.

## Locked versions verified (actual, `compiler/Cargo.lock`)
- `serde_json = 1.0.157`
- `libz-sys = 1.1.33`
- `url = 2.5.9`
- `form_urlencoded = 1.2.3`
- `ctutils = 0.4.9`
- `tokio = 1.54.2`
- `pin-project-lite = 0.2.19`
- `serde = 1.0.230`
- `serde_core = 1.0.230`
- `serde_derive = 1.0.230`
- `rusqlite = 0.44.0`
- `libsqlite3-sys = 0.41.0`

## Prior audit evidence (preserved)
- `cr1_audit1.log` (EXIT 1): reported `ctutils 0.4.2` RUSTSEC-2026-0385, `libsqlite3-sys 0.38.2` RUSTSEC-2026-0459, `url 2.5.8` RUSTSEC-2026-0592, `tokio 1.53.2` RUSTSEC-2026-0386 warning, yanked `pin-project-lite 0.2.17` / `serde* 1.0.229`.
- `cr1_audit2.log` (EXIT 0): post-fix clean.

## CR.4/CR.5 verification
- CR.4 rerun: `cargo +stable-x86_64-pc-windows-msvc audit` (compiler dir) EXIT 0 (`cr4_audit.log`, 230 deps scanned).
- CR.5 rerun: `cargo +stable-x86_64-pc-windows-msvc audit` (compiler dir) EXIT 0 (`cr5_audit.log`, 230 deps scanned). No vulnerability/error lines observed.

## rusqlite 0.44.0 migration note
- `compiler/src/ndb.rs` uses `stmt.column_names().map(|s| s.to_string()).collect()` (rusqlite 0.44 API). Compile/test/build verification passed (clippy/release/workspace/P15).

## CI
- GitHub Actions run `50591012680` (HEAD `14bab338...`): `dependency-audit` job = SUCCESS.
- Run `50663704876` (HEAD `e1b8648`, contains CR.4/CR.5 changes): `dependency-audit` job SUCCESS; entire run SUCCESS.
- Run `50665116787` (HEAD `bfa391a`): `dependency-audit` job SUCCESS.

## CR.6 verification
- Fresh local rerun: `cargo +stable-x86_64-pc-windows-msvc audit --no-fetch` EXIT 0 (`cr6_audit2.log`): 1673 advisories loaded from cached `advisory-db`, 230 crate dependencies scanned, no vulnerability/error lines.
- Earlier CR.6 attempt without `--no-fetch` failed only on a registry network fetch timeout (`cr6_audit.log`), not on any advisory.
- `compiler/Cargo.lock` unchanged between `14bab338` and HEAD; no dependency edits in CR.6.

## Status
- CR.1 dependency audit PASS (local reruns + CI dependency-audit jobs). No advisories suppressed.
