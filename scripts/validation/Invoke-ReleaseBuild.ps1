# Build, sign, verify, checksum and inventory a release in one command.
# Tauri signs the bundled app payload and installer through the bundle hook.
# Re-signing afterwards covers the standalone sentinel-desktop.exe, which Tauri
# restores after packaging, and gives the release one verified final pass.
[CmdletBinding()]
param(
    [switch]$SkipBuild,
    [switch]$SkipSign,
    [switch]$SkipChecksums,
    [switch]$SkipSbom
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$desktop = Join-Path $root "apps/desktop"

if (-not $SkipBuild) {
    Push-Location $desktop
    try {
        bun run tauri build
        if ($LASTEXITCODE -ne 0) {
            throw "tauri build failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        Pop-Location
    }
}

if (-not $SkipSign) {
    & (Join-Path $PSScriptRoot "Invoke-ReleaseSign.ps1")
}

if (-not $SkipChecksums) {
    & (Join-Path $PSScriptRoot "Get-ArtifactChecksums.ps1") `
        -Output (Join-Path $root "reports/validation/release-checksums.json")
}

if (-not $SkipSbom) {
    Push-Location $root
    try {
        bun scripts/validation/generate-sbom.mjs
        if ($LASTEXITCODE -ne 0) {
            throw "SBOM generation failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        Pop-Location
    }
}
