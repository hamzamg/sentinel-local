# Sentinel Local - Microsoft Defender read-only status.
# No preference, exclusion, signature or protection setting is modified.

param(
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)

. "$PSScriptRoot/Common.ps1"

$envelope = New-AuditEnvelope -Module "defender" -Description "Microsoft Defender observed state (read-only)"

if (-not (Get-Command Get-MpComputerStatus -ErrorAction SilentlyContinue)) {
    $envelope.data.available = $false
    $envelope.data.note = "Microsoft Defender PowerShell module is not available on this system."
    $null = Write-AuditFile -Envelope $envelope -OutputDirectory $OutputDirectory -Name "02-defender"
    return
}

$envelope.data.available = $true

Invoke-AuditStep -Envelope $envelope -Context "defender-status" -Action {
    $status = Get-MpComputerStatus -ErrorAction Stop
    $envelope.data.computer_status = [ordered]@{
        am_running_mode                = $status.AMRunningMode
        antivirus_enabled              = $status.AntivirusEnabled
        antispyware_enabled            = $status.AntispywareEnabled
        real_time_protection_enabled   = $status.RealTimeProtectionEnabled
        behavior_monitor_enabled       = $status.BehaviorMonitorEnabled
        ioav_protection_enabled        = $status.IoavProtectionEnabled
        on_access_protection_enabled   = $status.OnAccessProtectionEnabled
        tamper_protection_source       = $status.TamperProtectionSource
        is_tamper_protected            = $status.IsTamperProtected
        antivirus_signature_version    = $status.AntivirusSignatureVersion
        antivirus_signature_age_days   = $status.AntivirusSignatureAge
        antivirus_signature_last_updated = if ($status.AntivirusSignatureLastUpdated) { $status.AntivirusSignatureLastUpdated.ToUniversalTime().ToString("o") } else { $null }
        quick_scan_age_days            = $status.QuickScanAge
        full_scan_age_days             = $status.FullScanAge
        last_quick_scan_utc            = if ($status.QuickScanStartTime) { $status.QuickScanStartTime.ToUniversalTime().ToString("o") } else { $null }
        last_full_scan_utc             = if ($status.FullScanStartTime) { $status.FullScanStartTime.ToUniversalTime().ToString("o") } else { $null }
    }
}

Invoke-AuditStep -Envelope $envelope -Context "defender-preferences" -Action {
    $prefs = Get-MpPreference -ErrorAction Stop
    $exclusionPathCount = 0
    $exclusionExtensionCount = 0
    $exclusionProcessCount = 0
    if ($prefs.ExclusionPath) { $exclusionPathCount = @($prefs.ExclusionPath).Count }
    if ($prefs.ExclusionExtension) { $exclusionExtensionCount = @($prefs.ExclusionExtension).Count }
    if ($prefs.ExclusionProcess) { $exclusionProcessCount = @($prefs.ExclusionProcess).Count }

    $envelope.data.preferences = [ordered]@{
        disable_realtime_monitoring      = $prefs.DisableRealtimeMonitoring
        disable_behavior_monitoring      = $prefs.DisableBehaviorMonitoring
        disable_ioav_protection          = $prefs.DisableIOAVProtection
        disable_block_at_first_seen      = $prefs.DisableBlockAtFirstSeen
        pua_protection                   = $prefs.PUAProtection
        maps_reporting                   = $prefs.MAPSReporting
        submit_samples_consent           = $prefs.SubmitSamplesConsent
        cloud_block_level                = $prefs.CloudBlockLevel
        enable_controlled_folder_access  = $prefs.EnableControlledFolderAccess
        asr_rule_id_count                = if ($prefs.AttackSurfaceReductionRules_Ids) { @($prefs.AttackSurfaceReductionRules_Ids).Count } else { 0 }
        exclusion_path_count             = $exclusionPathCount
        exclusion_extension_count        = $exclusionExtensionCount
        exclusion_process_count          = $exclusionProcessCount
        note                             = "Exclusion values are intentionally not printed in audit output."
    }
}

Invoke-AuditStep -Envelope $envelope -Context "defender-detections" -Action {
    $detections = @()
    if (Get-Command Get-MpThreatDetection -ErrorAction SilentlyContinue) {
        $detections = @(
            Get-MpThreatDetection -ErrorAction SilentlyContinue |
                Sort-Object -Property InitialDetectionTime -Descending |
                Select-Object -First 20 ThreatID, ThreatStatusID, InitialDetectionTime, ActionSuccess, Resources
        )
    }
    $envelope.data.recent_threat_detections = [ordered]@{
        count    = $detections.Count
        entries  = @(
            $detections | ForEach-Object {
                [ordered]@{
                    threat_id          = $_.ThreatID
                    threat_status_id   = $_.ThreatStatusID
                    initial_detection  = if ($_.InitialDetectionTime) { $_.InitialDetectionTime.ToUniversalTime().ToString("o") } else { $null }
                    action_success     = $_.ActionSuccess
                    resource_count     = if ($_.Resources) { @($_.Resources).Count } else { 0 }
                }
            }
        )
    }

    $threats = @()
    if (Get-Command Get-MpThreat -ErrorAction SilentlyContinue) {
        $threats = @(Get-MpThreat -ErrorAction SilentlyContinue | Select-Object -First 20 ThreatName, SeverityID, IsActive, DidThreatExecute)
    }
    $envelope.data.threat_history = [ordered]@{
        count   = $threats.Count
        entries = $threats
    }
}

Invoke-AuditStep -Envelope $envelope -Context "defender-service" -Action {
    $service = Get-Service -Name WinDefend -ErrorAction SilentlyContinue
    $envelope.data.service = [ordered]@{
        name   = "WinDefend"
        status = if ($service) { $service.Status.ToString() } else { "not found" }
        start_type = if ($service) { (Get-CimInstance Win32_Service -Filter "Name='WinDefend'" -ErrorAction SilentlyContinue).StartMode } else { $null }
    }
}

$null = Write-AuditFile -Envelope $envelope -OutputDirectory $OutputDirectory -Name "02-defender"
