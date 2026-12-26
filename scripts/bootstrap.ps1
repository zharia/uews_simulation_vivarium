$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
    throw "Rustup is required. Install it from https://rustup.rs/ and rerun this script."
}

rustup toolchain install stable --profile minimal --component rustfmt --component clippy
rustup component add rustfmt clippy --toolchain stable

$denyVersion = cargo deny --version 2>$null
if ($LASTEXITCODE -ne 0 -or $denyVersion -notmatch "0\.22\.2") {
    cargo install cargo-deny --version 0.22.2 --locked
    if ($LASTEXITCODE -ne 0) { throw "cargo-deny installation failed." }
}

Write-Host "Vivarium development tools are ready. Run .\scripts\verify.ps1 before committing."
