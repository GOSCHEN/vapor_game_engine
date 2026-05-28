#!/usr/bin/env pwsh
# Serve a built example over HTTP on http://localhost:8080/
# Usage: ./tools/serve.ps1 [example-name] [-Port 8080]
param(
    [Parameter(Position = 0)]
    [string]$Example = "3d_basic",
    [int]$Port = 8080
)

$ErrorActionPreference = "Stop"
$repo = Resolve-Path (Join-Path $PSScriptRoot "..")
$dir = Join-Path $repo "examples/$Example"
if (-not (Test-Path $dir)) {
    Write-Error "Unknown example '$Example' (looked at $dir)"
}
if (-not (Test-Path (Join-Path $dir "pkg"))) {
    Write-Warning "pkg/ missing - run ./tools/build.ps1 $Example first"
}

Write-Host ">> http://localhost:$Port/  ($Example)" -ForegroundColor Cyan
$pyExe = Get-Command python -ErrorAction SilentlyContinue
if (-not $pyExe) { $pyExe = Get-Command py -ErrorAction SilentlyContinue }
if (-not $pyExe) {
    Write-Error "Need Python in PATH to serve the example. Install it, or serve $dir with any static HTTP server."
}
& $pyExe.Source -m http.server -d $dir $Port
