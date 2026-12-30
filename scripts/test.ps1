$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    python scripts/verify.py
    if ($LASTEXITCODE) { throw "Lean audit failed" }
    cargo test --workspace --locked
    if ($LASTEXITCODE) { throw "Rust tests failed" }
} finally { Pop-Location }
