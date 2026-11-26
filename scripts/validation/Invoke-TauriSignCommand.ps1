# Tauri bundle signing hook. Tauri passes each binary it is about to bundle as %1:
# the patched application EXE, NSIS plugin DLLs, the generated uninstaller and
# the final installer. All of them are signed with the same identity.
#
# If no identity is configured, the hook leaves the build unsigned so a clean
# checkout and CI can still produce an installer. A configured identity that
# fails to sign is a hard error; release builds must not silently downgrade.
param(
    [Parameter(Mandatory = $true, Position = 0)]
    [string]$Path
)

$ErrorActionPreference = "Stop"

# Tauri and some shells can expose PowerShell 7 module paths to Windows
# PowerShell 5.1, which makes Microsoft.PowerShell.Security fail to autoload.
if ($PSVersionTable.PSVersion.Major -le 5) {
    $windowsModuleRoots = @(
        (Join-Path $PSHOME "Modules"),
        (Join-Path $env:ProgramFiles "WindowsPowerShell\Modules"),
        (Join-Path $env:WINDIR "System32\WindowsPowerShell\v1.0\Modules")
    ) | Where-Object { Test-Path -LiteralPath $_ }
    $env:PSModulePath = $windowsModuleRoots -join ";"
}

$signingDir = $env:SENTINEL_SIGNING_DIR
if ([string]::IsNullOrWhiteSpace($signingDir)) {
    $signingDir = Join-Path $env:USERPROFILE "Sentinel-local-sig"
}
$pfx = $env:SENTINEL_SIGN_PFX
if ([string]::IsNullOrWhiteSpace($pfx)) {
    $pfx = Join-Path $signingDir "sentinel-local-dev.pfx"
}
$hasThumbprint = -not [string]::IsNullOrWhiteSpace($env:SENTINEL_SIGN_THUMBPRINT)
$hasPfx = Test-Path -LiteralPath $pfx
$hasPassword = (-not [string]::IsNullOrWhiteSpace($env:SENTINEL_SIGN_PFX_PASSWORD)) -or
    (-not [string]::IsNullOrWhiteSpace($env:SENTINEL_SIGN_PFX_PASSWORD_FILE)) -or
    (Test-Path -LiteralPath (Join-Path $signingDir "pfx-password.txt"))

if (-not $hasThumbprint -and -not ($hasPfx -and $hasPassword)) {
    Write-Warning "No signing identity configured; leaving $Path unsigned."
    exit 0
}

$signArgs = @{
    Exe = $Path
    Installer = ""
    SkipMissing = $true
}
if ($env:SENTINEL_SIGN_REQUIRE_TRUSTED -eq "1") {
    $signArgs.RequireTrusted = $true
}

& (Join-Path $PSScriptRoot "Invoke-ReleaseSign.ps1") @signArgs
