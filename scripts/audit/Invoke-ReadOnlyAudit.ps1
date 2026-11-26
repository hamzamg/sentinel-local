# Sentinel Local - orchestrates the read-only Windows security audit.
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/audit/Invoke-ReadOnlyAudit.ps1
#
# Every child script is read-only. Raw output is written under reports/initial/raw
# (git-ignored). A sanitized summary is written to reports/initial/audit-summary.json.
# No Windows setting, service, task, registry value or log is modified.

param(
    [string]$OutputDirectory = (Join-Path (Get-Location) "reports/initial")
)

. "$PSScriptRoot/Common.ps1"

$started = Get-Date
$rawDirectory = Join-Path $OutputDirectory "raw"
if (-not (Test-Path -LiteralPath $rawDirectory)) {
    New-Item -ItemType Directory -Force -Path $rawDirectory | Out-Null
}

$scripts = @(
    @{ File = "00-environment.ps1"; Module = "environment" },
    @{ File = "01-system.ps1"; Module = "system" },
    @{ File = "02-defender.ps1"; Module = "defender" },
    @{ File = "03-network.ps1"; Module = "network" },
    @{ File = "04-persistence.ps1"; Module = "persistence" },
    @{ File = "05-eventlog.ps1"; Module = "eventlog" }
)

$runResults = @()
foreach ($entry in $scripts) {
    $scriptPath = Join-Path $PSScriptRoot $entry.File
    $moduleStarted = Get-Date
    try {
        & $scriptPath -OutputDirectory $rawDirectory | Out-Null
        $runResults += [ordered]@{
            module = $entry.Module
            ok = $true
            duration_ms = [math]::Round(((Get-Date) - $moduleStarted).TotalMilliseconds)
            error = $null
        }
    }
    catch {
        $runResults += [ordered]@{
            module = $entry.Module
            ok = $false
            duration_ms = [math]::Round(((Get-Date) - $moduleStarted).TotalMilliseconds)
            error = $_.Exception.Message
        }
    }
}

function Read-AuditModule {
    param([string]$Name)
    $path = Join-Path $rawDirectory ($Name + ".json")
    if (-not (Test-Path -LiteralPath $path)) { return $null }
    try { return Get-Content -LiteralPath $path -Raw | ConvertFrom-Json } catch { return $null }
}

$environment = Read-AuditModule "00-environment"
$system = Read-AuditModule "01-system"
$defender = Read-AuditModule "02-defender"
$network = Read-AuditModule "03-network"
$persistence = Read-AuditModule "04-persistence"
$eventlog = Read-AuditModule "05-eventlog"

$warnings = @()
$toolchain = Get-NestedProperty $environment "data.toolchain"
if ($toolchain) {
    foreach ($toolName in @("rustc", "cargo", "bun", "node", "git")) {
        $present = Get-NestedProperty $toolchain ($toolName + ".present")
        if ($present -eq $false) { $warnings += "Missing build tool: $toolName" }
    }
    if ((Get-NestedProperty $toolchain "msvc_build_tools.present") -eq $false) {
        $warnings += "MSVC C++ build tools were not found via vswhere."
    }
}

$secureBoot = Get-NestedProperty $system "data.secure_boot.enabled"
if ($null -eq $secureBoot) {
    $warnings += "Secure Boot state could not be read."
}
elseif ($secureBoot -eq $false) {
    $warnings += "Secure Boot is disabled."
}
if ((Get-NestedProperty $system "data.uac.enable_lua") -eq 0) {
    $warnings += "UAC is disabled (EnableLUA=0)."
}

if ((Get-NestedProperty $defender "data.computer_status.antivirus_enabled") -eq $false) {
    $warnings += "Defender antivirus is disabled."
}
if ((Get-NestedProperty $defender "data.computer_status.real_time_protection_enabled") -eq $false) {
    $warnings += "Defender real-time protection is disabled."
}
$signatureAge = Get-NestedProperty $defender "data.computer_status.antivirus_signature_age_days"
if ($null -ne $signatureAge -and $signatureAge -gt 3) {
    $warnings += "Defender signatures are older than 3 days."
}

$sysmon = Get-NestedProperty $eventlog "data.sysmon"
if ($sysmon) {
    if (-not (Get-NestedProperty $sysmon "service_present") -and -not (Get-NestedProperty $sysmon "operational_channel_present")) {
        $warnings += "Sysmon is not installed; process/network/registry coverage depends on native auditing and polling."
    }
}

$channels = Get-NestedProperty $eventlog "data.channels"
if ($channels) {
    foreach ($channel in $channels) {
        if (-not $channel.readable) {
            $warnings += "Event channel not readable: $($channel.log_name)"
        }
    }
}

$firewallDisabled = @()
$firewallProfiles = Get-NestedProperty $network "data.firewall_profiles"
if ($firewallProfiles) {
    foreach ($profile in $firewallProfiles) {
        if ($profile.Enabled -eq $false) { $firewallDisabled += $profile.Name }
    }
}
if ($firewallDisabled.Count -gt 0) {
    $warnings += "Firewall profiles disabled: $($firewallDisabled -join ', ')"
}

$bitlockerStates = @()
$bitlockerVolumes = Get-NestedProperty $system "data.bitlocker.volumes"
if ($bitlockerVolumes) {
    foreach ($volume in $bitlockerVolumes) {
        $bitlockerStates += [string]$volume.VolumeStatus
    }
}

$summary = [ordered]@{
    schema_version = "1.0"
    generated_at   = (Get-SentinelUtcNow)
    read_only      = $true
    duration_ms    = [math]::Round(((Get-Date) - $started).TotalMilliseconds)
    run            = $runResults
    environment    = if ($environment) {
        [ordered]@{
            status           = Get-NestedProperty $environment "status"
            os_caption       = Get-NestedProperty $environment "data.os.caption"
            os_version       = Get-NestedProperty $environment "data.os.version"
            os_build         = Get-NestedProperty $environment "data.os.build_number"
            architecture     = Get-NestedProperty $environment "data.os.architecture"
            powershell       = Get-NestedProperty $environment "data.powershell.version"
            webview2         = Get-NestedProperty $environment "data.webview2.present"
            rustc            = Get-NestedProperty $environment "data.toolchain.rustc.version"
            bun              = Get-NestedProperty $environment "data.toolchain.bun.version"
            tauri_cli        = Get-NestedProperty $environment "data.toolchain.tauri_cli.version"
            msvc_build_tools = Get-NestedProperty $environment "data.toolchain.msvc_build_tools.present"
        }
    } else { $null }
    system         = if ($system) {
        [ordered]@{
            status                = Get-NestedProperty $system "status"
            administrator_context = Get-NestedProperty $system "data.identity.is_administrator_context"
            secure_boot           = $secureBoot
            uac_enabled           = Get-NestedProperty $system "data.uac.enable_lua"
            bitlocker             = $bitlockerStates
        }
    } else { $null }
    defender       = if ($defender) {
        [ordered]@{
            status             = Get-NestedProperty $defender "status"
            running_mode       = Get-NestedProperty $defender "data.computer_status.am_running_mode"
            real_time          = Get-NestedProperty $defender "data.computer_status.real_time_protection_enabled"
            antivirus          = Get-NestedProperty $defender "data.computer_status.antivirus_enabled"
            signature_age_days = $signatureAge
            recent_detections  = Get-NestedProperty $defender "data.recent_threat_detections.count"
        }
    } else { $null }
    network        = if ($network) {
        [ordered]@{
            status            = Get-NestedProperty $network "status"
            firewall_profiles = @(
                $firewallProfiles | ForEach-Object {
                    [ordered]@{ name = $_.Name; enabled = $_.Enabled }
                }
            )
            tcp_connections   = Get-NestedProperty $network "data.tcp.count"
            tcp_listening     = Get-NestedProperty $network "data.tcp.listening"
            udp_endpoints     = Get-NestedProperty $network "data.udp.count"
        }
    } else { $null }
    persistence    = if ($persistence) {
        [ordered]@{
            status            = Get-NestedProperty $persistence "status"
            processes         = Get-NestedProperty $persistence "data.processes.count"
            services          = Get-NestedProperty $persistence "data.services.count"
            startup_entries   = Get-NestedProperty $persistence "data.startup.count"
            scheduled_tasks   = Get-NestedProperty $persistence "data.scheduled_tasks.non_microsoft_count"
            drivers_running   = Get-NestedProperty $persistence "data.drivers.running_count"
            wmi_event_filters = Get-NestedProperty $persistence "data.wmi_subscriptions.event_filter_count"
        }
    } else { $null }
    eventlog       = if ($eventlog) {
        [ordered]@{
            status         = Get-NestedProperty $eventlog "status"
            sysmon_service = Get-NestedProperty $eventlog "data.sysmon.service_present"
            sysmon_feature = Get-NestedProperty $eventlog "data.sysmon.optional_feature_state"
            channels       = @(
                $channels | ForEach-Object {
                    [ordered]@{
                        name           = $_.log_name
                        exists         = $_.exists
                        enabled        = $_.enabled
                        readable       = $_.readable
                        record_count   = $_.record_count
                        max_size_bytes = $_.max_size_bytes
                    }
                }
            )
        }
    } else { $null }
    warnings       = $warnings
}

$summaryJson = $summary | ConvertTo-Json -Depth 10
$summaryPath = Join-Path $OutputDirectory "audit-summary.json"
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($summaryPath, $summaryJson, $utf8)

Write-Output "Read-only audit complete."
Write-Output "Sanitized summary: $summaryPath"
Write-Output "Raw module output: $rawDirectory"
if ($warnings.Count -gt 0) {
    Write-Output "Warnings:"
    foreach ($warning in $warnings) { Write-Output " - $warning" }
}
