param(
    [switch]$Mcp,
    [switch]$Smoke
)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "cargo not found on PATH. Install Rust via https://rustup.rs first."
    exit 1
}

if ($Mcp) {
    cargo run --release -p ubicraft-mcp
    exit $LASTEXITCODE
}

if ($Smoke) {
    cargo run -p ubicraft-app -- --smoke-test
    exit $LASTEXITCODE
}

cargo run --release -p ubicraft-app
exit $LASTEXITCODE
