$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { throw "Formatting check failed." }

cargo check --locked --workspace --all-targets
if ($LASTEXITCODE -ne 0) { throw "Compilation check failed." }

cargo clippy --locked --workspace --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { throw "Clippy failed." }

cargo test --locked --workspace --all-targets
if ($LASTEXITCODE -ne 0) { throw "Tests failed." }

cargo deny check
if ($LASTEXITCODE -ne 0) { throw "Dependency policy check failed." }

& (Join-Path $PSScriptRoot "check-action-pins.ps1")
if ($LASTEXITCODE -ne 0) { throw "Action pin check failed." }

Write-Host "All local verification checks passed."
