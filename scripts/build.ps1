$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    Push-Location lean
    try {
        lake build
        if ($LASTEXITCODE) { throw "Lake build failed" }
    } finally { Pop-Location }
    cargo build --workspace --locked
    if ($LASTEXITCODE) { throw "Cargo build failed" }
} finally { Pop-Location }
