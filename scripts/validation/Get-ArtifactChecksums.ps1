# Read-only SHA-256 manifest for release artifacts.
param(
    [string]$Installer = "$env:USERPROFILE\.cargo\shared-target\release\bundle\nsis\Sentinel Local_0.1.0_x64-setup.exe",
    [string]$Binary = "$env:USERPROFILE\.cargo\shared-target\release\sentinel-desktop.exe",
    [string]$Output = ""
)

$ErrorActionPreference = "Stop"
$paths = @($Installer, $Binary) | Where-Object { Test-Path -LiteralPath $_ }
if (-not $paths) {
    throw "No release artifact found. Build with 'bun run tauri build' first."
}

$manifest = foreach ($path in $paths) {
    $item = Get-Item -LiteralPath $path
    $hash = Get-FileHash -LiteralPath $path -Algorithm SHA256
    [pscustomobject]@{
        file = $item.FullName
        bytes = $item.Length
        sha256 = $hash.Hash.ToLowerInvariant()
    }
}

if ($Output) {
    $manifest | ConvertTo-Json -Depth 3 | Set-Content -LiteralPath $Output -Encoding UTF8
}
$manifest | Format-Table -AutoSize
