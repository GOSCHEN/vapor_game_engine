#!/usr/bin/env pwsh
# Build a vapor_game_engine example to WebAssembly.
# Usage: ./tools/build.ps1 [example-name] [-Release]
param(
    [Parameter(Position = 0)]
    [string]$Example = "3d_basic",
    [switch]$Release
)

$ErrorActionPreference = "Stop"
$repo = Resolve-Path (Join-Path $PSScriptRoot "..")
$dir = Join-Path $repo "examples/$Example"
if (-not (Test-Path $dir)) {
    Write-Error "Unknown example '$Example' (looked at $dir)"
}

$flag = if ($Release) { "--release" } else { "--dev" }
Write-Host ">> wasm-pack build --target web --out-dir pkg $flag  ($Example)" -ForegroundColor Cyan

Push-Location $dir
try {
    & wasm-pack build --target web --out-dir pkg $flag
    if ($LASTEXITCODE -ne 0) { throw "wasm-pack failed (exit $LASTEXITCODE)" }
}
finally {
    Pop-Location
}

Write-Host "Built $Example -> $dir\pkg" -ForegroundColor Green
Write-Host "Run './tools/serve.ps1 $Example' to open it in the browser."
