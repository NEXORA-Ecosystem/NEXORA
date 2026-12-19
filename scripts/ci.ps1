# NEXORA local CI mirror — runs the same checks as .github/workflows/ci.yml.
# CI matrix (ubuntu/macos/windows) cannot be mirrored locally; this runs the
# Linux-equivalent command set on the current machine.
$ErrorActionPreference = "Stop"
Push-Location (Join-Path (Join-Path $PSScriptRoot "..") "compiler")
try {
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw "cargo fmt --check failed" }

    cargo clippy --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed" }

    cargo test --workspace --no-fail-fast
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }

    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }

    Write-Output "local CI: all checks passed"
} finally {
    Pop-Location
}
