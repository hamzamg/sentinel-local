# Sign release artifacts with a PFX or a certificate already in a Windows store.
#
# Development default: the local self-signed certificate in -SigningDir.
# Production: set SENTINEL_SIGN_THUMBPRINT (preferred) or SENTINEL_SIGN_PFX and
# SENTINEL_SIGN_PFX_PASSWORD, then pass -RequireTrusted. A CA-issued certificate
# and SmartScreen reputation are external prerequisites; this script cannot
# purchase a certificate or manufacture reputation.
[CmdletBinding()]
param(
    [string]$SigningDir = $env:SENTINEL_SIGNING_DIR,
    [string]$PfxPath = $env:SENTINEL_SIGN_PFX,
    [string]$PfxPasswordFile = $env:SENTINEL_SIGN_PFX_PASSWORD_FILE,
    [string]$PfxPassword = $env:SENTINEL_SIGN_PFX_PASSWORD,
    [string]$Thumbprint = $env:SENTINEL_SIGN_THUMBPRINT,
    [string]$Exe = "$env:USERPROFILE\.cargo\shared-target\release\sentinel-desktop.exe",
    [string]$Installer = "$env:USERPROFILE\.cargo\shared-target\release\bundle\nsis\Sentinel Local_0.1.0_x64-setup.exe",
    [string[]]$AdditionalArtifacts = @(),
    [string]$TimestampUrl = "http://timestamp.digicert.com",
    [switch]$RequireTrusted,
    [switch]$AllowNoTimestamp,
    [switch]$SkipMissing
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
$codeSigningEku = "1.3.6.1.5.5.7.3.3"

if ([string]::IsNullOrWhiteSpace($SigningDir)) {
    $SigningDir = Join-Path $env:USERPROFILE "Sentinel-local-sig"
}
if ([string]::IsNullOrWhiteSpace($PfxPath)) {
    $PfxPath = Join-Path $SigningDir "sentinel-local-dev.pfx"
}

function Resolve-SigningCertificate {
    if (-not [string]::IsNullOrWhiteSpace($Thumbprint)) {
        $normalized = $Thumbprint.Replace(" ", "").ToUpperInvariant()
        $certificate = @(
            Get-ChildItem Cert:\CurrentUser\My, Cert:\LocalMachine\My -ErrorAction SilentlyContinue |
                Where-Object { $_.Thumbprint -eq $normalized }
        ) | Select-Object -First 1
        if (-not $certificate) {
            throw "No certificate with thumbprint $normalized in CurrentUser\My or LocalMachine\My"
        }
        return $certificate
    }

    if (-not (Test-Path -LiteralPath $PfxPath)) {
        throw "Signing certificate PFX not found: $PfxPath"
    }
    if ([string]::IsNullOrWhiteSpace($PfxPassword)) {
        if ([string]::IsNullOrWhiteSpace($PfxPasswordFile)) {
            $PfxPasswordFile = Join-Path $SigningDir "pfx-password.txt"
        }
        if (-not (Test-Path -LiteralPath $PfxPasswordFile)) {
            throw "PFX password file not found: $PfxPasswordFile (or set SENTINEL_SIGN_PFX_PASSWORD)"
        }
        $PfxPassword = (Get-Content -LiteralPath $PfxPasswordFile -Raw).Trim()
    }
    if ([string]::IsNullOrWhiteSpace($PfxPassword)) {
        throw "PFX password is empty"
    }

    $secure = ConvertTo-SecureString $PfxPassword -AsPlainText -Force
    return Import-PfxCertificate -FilePath $PfxPath -CertStoreLocation "Cert:\CurrentUser\My" -Password $secure
}

function Assert-SigningCertificate([System.Security.Cryptography.X509Certificates.X509Certificate2]$certificate) {
    if (-not $certificate.HasPrivateKey) {
        throw "Certificate has no private key: $($certificate.Subject)"
    }
    if ($certificate.NotAfter -le (Get-Date)) {
        throw "Certificate expired at $($certificate.NotAfter): $($certificate.Subject)"
    }
    $usage = @($certificate.EnhancedKeyUsageList | ForEach-Object { [string]$_.ObjectId })
    if ($usage.Count -gt 0 -and $usage -notcontains $codeSigningEku) {
        throw "Certificate does not include the Code Signing EKU: $($certificate.Subject)"
    }
    if ($usage.Count -eq 0) {
        Write-Warning "Certificate has no EKU extension; verify it is a code-signing certificate."
    }
    Write-Host "Signing certificate: $($certificate.Subject)"
    Write-Host "Thumbprint: $($certificate.Thumbprint)"
    Write-Host "Valid until: $($certificate.NotAfter)"
}

function Get-Arts {
    $candidates = @($Exe, $Installer) + @($AdditionalArtifacts)
    $resolved = @()
    foreach ($candidate in $candidates) {
        if ([string]::IsNullOrWhiteSpace($candidate)) {
            continue
        }
        if (Test-Path -LiteralPath $candidate) {
            $resolved += (Resolve-Path -LiteralPath $candidate).Path
        } elseif ($SkipMissing) {
            Write-Warning "Skipping missing artifact: $candidate"
        } else {
            throw "Artifact not found: $candidate"
        }
    }
    return @($resolved | Select-Object -Unique)
}

$certificate = Resolve-SigningCertificate
Assert-SigningCertificate $certificate
$artifacts = Get-Arts
if ($artifacts.Count -eq 0) {
    throw "No release artifacts to sign"
}

$results = @()
foreach ($path in $artifacts) {
    Write-Host "Signing: $path"
    $signed = $null
    try {
        $signed = Set-AuthenticodeSignature -FilePath $path -Certificate $certificate `
            -TimestampServer $TimestampUrl -HashAlgorithm SHA256
    }
    catch {
        if (-not $AllowNoTimestamp) {
            throw "Signing with an RFC3161 timestamp failed for $path. Retry, fix network access, or pass -AllowNoTimestamp for a development-only signature. Error: $_"
        }
        Write-Warning "Timestamp failed for $path; signing without a timestamp because -AllowNoTimestamp was set."
        $signed = Set-AuthenticodeSignature -FilePath $path -Certificate $certificate -HashAlgorithm SHA256
    }

    $verified = Get-AuthenticodeSignature -FilePath $path
    if (-not $verified.SignerCertificate) {
        throw "No signer certificate after signing: $path (status $($signed.Status))"
    }
    if ($verified.SignerCertificate.Thumbprint -ne $certificate.Thumbprint) {
        throw "Unexpected signer on $path : $($verified.SignerCertificate.Thumbprint)"
    }
    $timestamped = $null -ne $verified.TimeStamperCertificate
    if (-not $timestamped -and -not $AllowNoTimestamp) {
        throw "Signature for $path has no timestamp; release artifacts must be timestamped"
    }
    $trusted = $verified.Status -eq "Valid"
    if ($RequireTrusted -and -not $trusted) {
        throw "Signature for $path is not trusted by Windows: $($verified.Status) - $($verified.StatusMessage)"
    }

    $results += [pscustomobject]@{
        file = $path
        status = $verified.Status
        trusted = $trusted
        timestamped = $timestamped
        signer = $verified.SignerCertificate.Subject
        thumbprint = $verified.SignerCertificate.Thumbprint
        sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
    }
}

$results | Format-List
if (-not $RequireTrusted) {
    Write-Host "Development signing complete. Untrusted-root status is expected for the self-signed certificate; use -RequireTrusted with a CA-issued certificate for a public release."
}
