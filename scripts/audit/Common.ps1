# Sentinel Local - shared helpers for read-only audit scripts.
# This file performs no system changes. It only formats and writes local JSON files.

Set-StrictMode -Version 2.0
$ErrorActionPreference = "Stop"

function Get-SentinelUtcNow {
    (Get-Date).ToUniversalTime().ToString("o")
}

function New-AuditEnvelope {
    param(
        [Parameter(Mandatory = $true)][string]$Module,
        [string]$Description = ""
    )

    [ordered]@{
        schema_version = "1.0"
        module         = $Module
        description    = $Description
        generated_at   = (Get-SentinelUtcNow)
        read_only      = $true
        status         = "ok"
        data           = [ordered]@{}
        errors         = @()
    }
}

function Add-AuditError {
    param(
        [Parameter(Mandatory = $true)]$Envelope,
        [Parameter(Mandatory = $true)]$ErrorRecord,
        [string]$Context = ""
    )

    $message = $ErrorRecord.Exception.Message
    if ([string]::IsNullOrWhiteSpace($message) -and $null -ne $ErrorRecord) {
        $message = [string]$ErrorRecord
    }
    $Envelope.errors += [ordered]@{
        context = $Context
        type    = $ErrorRecord.Exception.GetType().Name
        message = $message
    }
    if ($Envelope.status -eq "ok") { $Envelope.status = "partial" }
}

function Invoke-AuditStep {
    param(
        [Parameter(Mandatory = $true)]$Envelope,
        [Parameter(Mandatory = $true)][string]$Context,
        [Parameter(Mandatory = $true)][scriptblock]$Action
    )

    try {
        & $Action
    }
    catch {
        Add-AuditError -Envelope $Envelope -ErrorRecord $_ -Context $Context
        $null
    }
}

function Write-AuditFile {
    param(
        [Parameter(Mandatory = $true)]$Envelope,
        [Parameter(Mandatory = $true)][string]$OutputDirectory,
        [Parameter(Mandatory = $true)][string]$Name
    )

    if (-not (Test-Path -LiteralPath $OutputDirectory)) {
        New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null
    }
    $path = Join-Path $OutputDirectory ($Name + ".json")
    $json = $Envelope | ConvertTo-Json -Depth 10
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($path, $json, $utf8)
    Write-Output $path
}

function Get-CommandVersion {
    param([Parameter(Mandatory = $true)][string]$Name)
    $command = Get-Command $Name -ErrorAction SilentlyContinue
    if ($null -eq $command) {
        return [ordered]@{ present = $false; version = $null }
    }
    $version = $null
    try {
        $version = (& $Name --version 2>&1 | Select-Object -First 1).ToString().Trim()
    }
    catch {
        $version = $null
    }
    [ordered]@{ present = $true; version = $version; source = $command.Source }
}

function Get-ExecutableFromCommandLine {
    param([string]$CommandLine)

    if ([string]::IsNullOrWhiteSpace($CommandLine)) {
        return [ordered]@{ executable = $null; has_arguments = $false }
    }
    $trimmed = $CommandLine.Trim()
    $executable = $trimmed
    $hasArguments = $false
    if ($trimmed.StartsWith('"')) {
        $closing = $trimmed.IndexOf('"', 1)
        if ($closing -gt 1) {
            $executable = $trimmed.Substring(1, $closing - 1)
            $hasArguments = $closing -lt ($trimmed.Length - 1)
        }
    }
    else {
        $exeMarker = $trimmed.ToLowerInvariant().IndexOf(".exe")
        if ($exeMarker -ge 0) {
            $candidate = [Environment]::ExpandEnvironmentVariables($trimmed.Substring(0, $exeMarker + 4))
            if (Test-Path -LiteralPath $candidate -PathType Leaf) {
                $executable = $candidate
                $hasArguments = ($exeMarker + 4) -lt $trimmed.Length
            }
            else {
                $firstSpace = $trimmed.IndexOf(' ')
                if ($firstSpace -gt 0) {
                    $executable = $trimmed.Substring(0, $firstSpace)
                    $hasArguments = $true
                }
            }
        }
        else {
            $firstSpace = $trimmed.IndexOf(' ')
            if ($firstSpace -gt 0) {
                $executable = $trimmed.Substring(0, $firstSpace)
                $hasArguments = $true
            }
        }
    }
    $executable = [Environment]::ExpandEnvironmentVariables($executable)
    [ordered]@{ executable = $executable; has_arguments = $hasArguments }
}

function Get-FileSha256Safe {
    param([string]$Path)

    if ([string]::IsNullOrWhiteSpace($Path) -or -not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        return $null
    }
    try {
        return (Get-FileHash -LiteralPath $Path -Algorithm SHA256 -ErrorAction Stop).Hash.ToLowerInvariant()
    }
    catch {
        return $null
    }
}

function Get-NestedProperty {
    param($Object, [string]$Path)

    $current = $Object
    foreach ($part in $Path.Split('.')) {
        if ($null -eq $current) { return $null }
        $property = $current.PSObject.Properties[$part]
        if ($null -eq $property) { return $null }
        $current = $property.Value
    }
    return $current
}

