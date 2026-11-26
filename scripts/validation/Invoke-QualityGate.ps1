# Sentinel Local - quality gate.
# Runs local formatting, lint, tests and production builds. It never changes
# Windows settings or installs anything.

param(
    [switch]$SkipFrontendInstall,
    [switch]$SkipE2E,
    [switch]$RunAudit
)

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$desktop = Join-Path $root "apps/desktop"
$outDir = Join-Path $root "reports/validation"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$results = @()

function Invoke-Gate {
    param(
        [string]$Name,
        [string]$WorkingDirectory,
        [scriptblock]$Action
    )
    $started = Get-Date
    Write-Output "== $Name"
    try {
        & $Action
        $ok = $LASTEXITCODE -eq 0
        $errorText = if ($ok) { $null } else { "exit code $LASTEXITCODE" }
    }
    catch {
        $ok = $false
        $errorText = $_.Exception.Message
    }
    $script:results += [ordered]@{
        name = $Name
        working_directory = $WorkingDirectory
        ok = $ok
        duration_ms = [math]::Round(((Get-Date) - $started).TotalMilliseconds)
        error = $errorText
    }
    if (-not $ok) { Write-Output "   FAILED: $errorText" }
    else { Write-Output "   PASS" }
}

Push-Location $root
Invoke-Gate "cargo fmt --all --check" $root { cargo fmt --all --check }
Invoke-Gate "cargo clippy --workspace --all-targets -- -D warnings" $root {
    cargo clippy --workspace --all-targets -- -D warnings
}
Invoke-Gate "cargo test --workspace" $root { cargo test --workspace }
Invoke-Gate "file size policy" $root { bun scripts/validation/check-file-sizes.mjs }
if ($RunAudit) {
    Invoke-Gate "cargo audit" $root { cargo audit }
}

Push-Location $desktop
if (-not $SkipFrontendInstall) {
    Invoke-Gate "bun install --frozen-lockfile" $desktop { bun install --frozen-lockfile }
}
Invoke-Gate "biome check ." $desktop { bunx biome check . }
Invoke-Gate "frontend tests" $desktop { bun run test }
if (-not $SkipE2E) {
    Invoke-Gate "frontend E2E (Chrome)" $desktop { bun run test:e2e }
}
Invoke-Gate "frontend production build" $desktop { bun run build }
if ($RunAudit) {
    Invoke-Gate "bun dependency audit" $desktop { bun audit --json }
}
Pop-Location
Pop-Location

$failed = @($results | Where-Object { -not $_.ok })
$summary = [ordered]@{
    generated_at = (Get-Date).ToUniversalTime().ToString("o")
    read_only = $true
    overall_ok = ($failed.Count -eq 0)
    results = $results
}
$json = $summary | ConvertTo-Json -Depth 8
$utf8 = New-Object System.Text.UTF8Encoding($false)
$jsonPath = Join-Path $outDir "quality-gate.json"
[System.IO.File]::WriteAllText($jsonPath, $json, $utf8)

$md = @("# Quality Gate", "", "Generated: $($summary.generated_at)", "", "| Gate | Result | Duration |", "|---|---|---|")
foreach ($item in $results) {
    $status = if ($item.ok) { "PASS" } else { "FAIL" }
    $md += "| $($item.name) | $status | $($item.duration_ms) ms |"
}
$md += ""
$mdPath = Join-Path $outDir "quality-gate.md"
[System.IO.File]::WriteAllText($mdPath, ($md -join "`n"), $utf8)
Write-Output "Report: $mdPath"

if ($failed.Count -gt 0) { exit 1 }
