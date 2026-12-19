# Contributing & Release

- Branch from main; one phase = one PR.
- Required checks (CI): `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace --no-fail-fast`, and `cargo build --release` on ubuntu/macos/windows. Local equivalent command set: `scripts/ci.ps1` (single-machine mirror only; not a substitute for the GitHub OS matrix).
- Bug = failing test repro first. Real defect discovered in another subsystem? Document the dependency and gate against its own phase before changing it.
- Honest status rule: no "PRODUCTION READY"/release-readiness claim without evidence (see `PRODUCTION_READINESS.md` and relevant Phase/closure reports). Do not report dirty-worktree green results as committed-HEAD evidence.
- Release: push a `v*` tag — `release.yml` builds matrix artifacts, hashes them into `SHA256SUMS`, and drafts GitHub notes. Local packaging scripts (`scripts/package-release.ps1`, `scripts/package-release.sh`) run quality gates by default; `-SkipTests` is local-iteration only and is not release-grade evidence.
- Governance/architecture changes: write an Architecture Change Request in the PR description before code.
