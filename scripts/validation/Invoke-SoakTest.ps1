param(
    [int]$Minutes = 15,
    [int]$IntervalSeconds = 30,
    [switch]$HideWindow,
    [string]$Executable = "$env:USERPROFILE\.cargo\shared-target\release\sentinel-desktop.exe",
    [string]$OutputPath = "reports/validation/soak-test.json"
)

$ErrorActionPreference = "Stop"
if ($Minutes -lt 1) { throw "Minutes must be at least 1." }
if (-not (Test-Path -LiteralPath $Executable)) {
    throw "Release executable not found: $Executable. Build it with 'bun run tauri build -- --no-bundle'."
}
if (Get-Process -Name "sentinel-desktop" -ErrorAction SilentlyContinue) {
    throw "Stop any running sentinel-desktop process before the soak test."
}

$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$resolvedOutput = if ([System.IO.Path]::IsPathRooted($OutputPath)) {
    $OutputPath
} else {
    Join-Path $repoRoot $OutputPath
}
$outputDirectory = Split-Path -Parent $resolvedOutput
if ($outputDirectory) { New-Item -ItemType Directory -Path $outputDirectory -Force | Out-Null }

$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$root = Join-Path $env:TEMP "sentinel-soak-$stamp"
$dataRoot = Join-Path $root "SentinelData"
New-Item -ItemType Directory -Path $dataRoot -Force | Out-Null

$originalDataDir = $env:SENTINEL_DATA_DIR
$env:SENTINEL_DATA_DIR = $dataRoot
$process = $null
$samples = [System.Collections.Generic.List[object]]::new()
$startedAt = Get-Date

function Get-DirectorySize {
    param([string]$Path)
    if (-not (Test-Path -LiteralPath $Path)) { return 0 }
    return (Get-ChildItem -LiteralPath $Path -Recurse -File -ErrorAction SilentlyContinue |
        Measure-Object -Property Length -Sum).Sum
}

try {
    $process = Start-Process -FilePath $Executable -PassThru
    if ($HideWindow) {
        Start-Sleep -Seconds 4
        $process.Refresh()
        if ($process.MainWindowHandle -ne 0) {
            Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class SentinelWindow {
    [DllImport("user32.dll")]
    public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
}
"@
            $null = [SentinelWindow]::ShowWindow($process.MainWindowHandle, 0)
        }
    }
    $lastCpu = $process.TotalProcessorTime.TotalSeconds
    $deadline = (Get-Date).AddMinutes($Minutes)

    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Seconds $IntervalSeconds
        if ($process.HasExited) { break }

        $db = Join-Path $dataRoot "sentinel.db"
        $wal = Join-Path $dataRoot "sentinel.db-wal"
        $cpu = $process.TotalProcessorTime.TotalSeconds
        $sample = [pscustomobject]@{
            timestamp = (Get-Date).ToUniversalTime().ToString("o")
            elapsedSeconds = [math]::Round(((Get-Date) - $startedAt).TotalSeconds, 1)
            workingSetMB = [math]::Round($process.WorkingSet64 / 1MB, 2)
            privateMemoryMB = [math]::Round($process.PrivateMemorySize64 / 1MB, 2)
            cpuSecondsTotal = [math]::Round($cpu, 2)
            cpuPercentOfOneCore = [math]::Round((($cpu - $lastCpu) / $IntervalSeconds) * 100, 2)
            databaseMB = if (Test-Path -LiteralPath $db) { [math]::Round((Get-Item -LiteralPath $db).Length / 1MB, 2) } else { 0 }
            walMB = if (Test-Path -LiteralPath $wal) { [math]::Round((Get-Item -LiteralPath $wal).Length / 1MB, 2) } else { 0 }
            dataDirectoryMB = [math]::Round((Get-DirectorySize $dataRoot) / 1MB, 2)
        }
        $lastCpu = $cpu
        $samples.Add($sample)
        Write-Output ("{0,7:N0}s  ws={1,6:N2}MB private={2,6:N2}MB cpu={3,5:N2}% db={4,5:N2}MB wal={5,5:N2}MB" -f `
            $sample.elapsedSeconds, $sample.workingSetMB, $sample.privateMemoryMB, `
            $sample.cpuPercentOfOneCore, $sample.databaseMB, $sample.walMB)
    }

    $exitedEarly = $process.HasExited
    $forcedStop = $false
    if (-not $exitedEarly) {
        $null = $process.CloseMainWindow()
        if (-not $process.WaitForExit(15000)) {
            $forcedStop = $true
            Stop-Process -Id $process.Id -Force
            $process.WaitForExit()
        }
    }
}
finally {
    $env:SENTINEL_DATA_DIR = $originalDataDir
    if ($process -and -not $process.HasExited) {
        Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
    }
}

$summary = [pscustomobject]@{
    generatedAt = (Get-Date).ToUniversalTime().ToString("o")
    durationMinutes = $Minutes
    executable = $Executable
    isolatedDataDirectory = $dataRoot
    exitedEarly = $exitedEarly
    exitCode = if ($exitedEarly) { $process.ExitCode } else { $null }
    forcedStop = $forcedStop
    sampleCount = $samples.Count
    firstSample = if ($samples.Count) { $samples[0] } else { $null }
    lastSample = if ($samples.Count) { $samples[$samples.Count - 1] } else { $null }
    samples = $samples
}
$summary | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $resolvedOutput -Encoding utf8
Write-Output "Soak report: $resolvedOutput"
