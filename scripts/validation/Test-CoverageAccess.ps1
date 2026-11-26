# Read-only coverage access check.
#
# This script never enables a channel, changes an ACL, edits audit policy or
# writes to the event log. It records what the current session can read so the
# owner can decide whether to grant access. Run it normally for the standard-user
# view, then run it once from an elevated PowerShell only if you want the
# elevated view as well.
param(
    [string]$Output = "reports/validation/coverage-access.json",
    [string[]]$Channels = @(
        "Microsoft-Windows-Sysmon/Operational",
        "Security",
        "Microsoft-Windows-TaskScheduler/Operational",
        "System",
        "Application",
        "Microsoft-Windows-Windows Defender/Operational"
    )
)

$ErrorActionPreference = "Continue"
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator
)

function Get-ChannelState([string]$channel) {
    $enabled = $null
    $recordCount = $null
    $readable = $false
    $latest = $null
    $latestId = $null
    $errorText = $null

    try {
        $log = Get-WinEvent -ListLog $channel -ErrorAction Stop
        $enabled = [bool]$log.IsEnabled
        $recordCount = [int64]$log.RecordCount
    }
    catch {
        # Get-WinEvent can be denied before it reports metadata. wevtutil gl is
        # read-only and usually still returns the configured state.
        $raw = (& wevtutil.exe gl $channel 2>&1 | Out-String)
        if ($raw -match "enabled:\s*(true|false)") {
            $enabled = $Matches[1].ToLowerInvariant() -eq "true"
        }
        if ($raw -match "numberOfLogRecords:\s*(\d+)") {
            $recordCount = [int64]$Matches[1]
        }
    }

    try {
        $event = Get-WinEvent -LogName $channel -MaxEvents 1 -ErrorAction Stop
        $readable = $true
        $latest = if ($event.TimeCreated) { $event.TimeCreated.ToUniversalTime().ToString("o") } else { $null }
        $latestId = [int]$event.Id
    }
    catch {
        $errorText = $_.Exception.Message
    }

    [pscustomobject]@{
        channel = $channel
        enabled = $enabled
        readable = $readable
        recordCount = $recordCount
        latestUtc = $latest
        latestEventId = $latestId
        error = $errorText
    }
}

$channelsResult = foreach ($channel in $Channels) {
    Get-ChannelState $channel
}

$auditResult = @()
foreach ($subcategory in @("Logon", "Audit Policy Change", "Sensitive Privilege Use")) {
    try {
        $raw = & auditpol.exe /get "/subcategory:$subcategory" 2>&1
        if ($LASTEXITCODE -ne 0) {
            throw ($raw -join " ")
        }
        $auditResult += [pscustomobject]@{
            subcategory = $subcategory
            readable = $true
            result = ($raw | Where-Object { $_.Trim() } | Select-Object -Last 1)
        }
    }
    catch {
        $auditResult += [pscustomobject]@{
            subcategory = $subcategory
            readable = $false
            result = $_.Exception.Message
        }
    }
}

$services = @()
foreach ($name in @("Sysmon", "SysmonDrv")) {
    $service = Get-Service -Name $name -ErrorAction SilentlyContinue
    $services += [pscustomobject]@{
        name = $name
        present = [bool]$service
        status = if ($service) { $service.Status.ToString() } else { $null }
        startType = if ($service) { $service.StartType.ToString() } else { $null }
    }
}

$report = [pscustomobject]@{
    generatedAt = (Get-Date).ToUniversalTime().ToString("o")
    elevated = $isAdmin
    readOnly = $true
    channels = $channelsResult
    services = $services
    auditPolicy = $auditResult
}

$directory = Split-Path -Parent $Output
if ($directory) {
    New-Item -ItemType Directory -Force -Path $directory | Out-Null
}
$report | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $Output -Encoding UTF8

$channelsResult | Format-Table -AutoSize
$services | Format-Table -AutoSize
$auditResult | Format-Table -AutoSize
Write-Host "Coverage report written to $Output"
