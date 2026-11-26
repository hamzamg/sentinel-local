# Sentinel Local - event channel, audit policy and Sysmon discovery (read-only).
# Sysmon is not installed, reconfigured or started. `sysmon -c` is deliberately not run.

param(
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)

. "$PSScriptRoot/Common.ps1"

$envelope = New-AuditEnvelope -Module "eventlog" -Description "Event channels, audit policy and Sysmon availability"

$channels = @(
    "Security",
    "System",
    "Application",
    "Microsoft-Windows-Sysmon/Operational",
    "Microsoft-Windows-Windows Defender/Operational",
    "Microsoft-Windows-PowerShell/Operational",
    "Microsoft-Windows-TaskScheduler/Operational",
    "Microsoft-Windows-WMI-Activity/Operational",
    "Microsoft-Windows-TerminalServices-LocalSessionManager/Operational"
)

function Get-SafeProperty {
    param($Object, [string]$Name)
    if ($null -eq $Object) { return $null }
    $property = $Object.PSObject.Properties[$Name]
    if ($null -eq $property) { return $null }
    return $property.Value
}

Invoke-AuditStep -Envelope $envelope -Context "channels" -Action {
    $results = @()
    foreach ($name in $channels) {
        $config = $null
        $lookupError = $null
        try {
            $config = Get-WinEvent -ListLog $name -ErrorAction Stop
        }
        catch {
            $lookupError = $_.Exception.Message
        }
        if ($null -eq $config) {
            $results += [ordered]@{
                log_name       = $name
                exists         = $null
                enabled        = $null
                record_count   = $null
                max_size_bytes = $null
                log_mode       = $null
                last_write_utc = $null
                readable       = $false
                read_error     = if ($lookupError) { $lookupError } else { "channel not found" }
            }
            continue
        }
        $readable = $false
        $readError = $null
        $newestRecordId = $null
        $newestRecordUtc = $null
        try {
            $event = Get-WinEvent -LogName $name -MaxEvents 1 -ErrorAction Stop
            $readable = $true
            if ($event) {
                $newestRecordId = $event.RecordId
                $newestRecordUtc = $event.TimeCreated.ToUniversalTime().ToString("o")
            }
        }
        catch {
            $readError = $_.Exception.Message
        }
        $logMode = Get-SafeProperty $config "LogMode"
        $lastWrite = Get-SafeProperty $config "LastWriteTime"
        $results += [ordered]@{
            log_name       = $name
            exists         = $true
            enabled        = Get-SafeProperty $config "IsEnabled"
            record_count   = Get-SafeProperty $config "RecordCount"
            oldest_record  = Get-SafeProperty $config "OldestRecordNumber"
            max_size_bytes = Get-SafeProperty $config "MaximumSizeInBytes"
            log_mode       = if ($null -ne $logMode) { $logMode.ToString() } else { $null }
            last_write_utc = if ($lastWrite) { ([datetime]$lastWrite).ToUniversalTime().ToString("o") } else { $null }
            readable       = $readable
            newest_record_id = $newestRecordId
            newest_record_utc = $newestRecordUtc
            read_error     = $readError
        }
    }
    $envelope.data.channels = $results
}

Invoke-AuditStep -Envelope $envelope -Context "audit-policy" -Action {
    $output = @(& auditpol.exe /get /category:* 2>&1)
    $text = ($output | Out-String)
    $envelope.data.audit_policy = [ordered]@{
        collected = $true
        line_count = @($output).Count
        raw_lines = @($output | ForEach-Object { $_.ToString() })
        note = "auditpol /get is a read-only query. No policy was changed."
    }
    if ($text -match "Access is denied") {
        $envelope.data.audit_policy.collected = $false
        $envelope.data.audit_policy.note = "Access denied while reading audit policy."
    }
}

Invoke-AuditStep -Envelope $envelope -Context "sysmon-discovery" -Action {
    $services = @(
        Get-CimInstance -ClassName Win32_Service -ErrorAction SilentlyContinue |
            Where-Object { $_.Name -like "Sysmon*" } |
            Select-Object Name, DisplayName, State, StartMode, PathName
    )
    $sysmonCommand = Get-Command sysmon.exe -ErrorAction SilentlyContinue
    $driverCandidates = @(
        "C:\Windows\System32\drivers\SysmonDrv.sys",
        "C:\Windows\System32\drivers\Sysmondrv.sys"
    )
    $driverFiles = @(
        foreach ($candidate in $driverCandidates) {
            if (Test-Path -LiteralPath $candidate) {
                $file = Get-Item -LiteralPath $candidate
                [ordered]@{
                    path = $file.FullName
                    length = $file.Length
                    version = $file.VersionInfo.FileVersion
                    sha256 = Get-FileSha256Safe -Path $file.FullName
                }
            }
        }
    )
    $optionalFeature = $null
    $optionalFeatureError = $null
    if (Get-Command Get-WindowsOptionalFeature -ErrorAction SilentlyContinue) {
        try {
            $feature = Get-WindowsOptionalFeature -Online -FeatureName Sysmon -ErrorAction Stop
            $optionalFeature = $feature.State.ToString()
        }
        catch {
            $optionalFeatureError = $_.Exception.Message
        }
    }
    $channel = Get-WinEvent -ListLog "Microsoft-Windows-Sysmon/Operational" -ErrorAction SilentlyContinue
    $envelope.data.sysmon = [ordered]@{
        service_present          = $services.Count -gt 0
        services                 = $services
        sysmon_executable_found  = $null -ne $sysmonCommand
        sysmon_executable_path   = if ($sysmonCommand) { $sysmonCommand.Source } else { $null }
        driver_files             = $driverFiles
        optional_feature_state   = $optionalFeature
        optional_feature_error   = $optionalFeatureError
        operational_channel_present = $null -ne $channel
        operational_channel_enabled = if ($channel) { $channel.IsEnabled } else { $null }
        note                     = "No Sysmon installation or configuration command was executed."
    }
}

Invoke-AuditStep -Envelope $envelope -Context "powershell-logging" -Action {
    $scriptBlock = Get-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\PowerShell\ScriptBlockLogging" -ErrorAction SilentlyContinue
    $moduleLogging = Get-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\PowerShell\ModuleLogging" -ErrorAction SilentlyContinue
    $transcription = Get-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription" -ErrorAction SilentlyContinue
    $envelope.data.powershell_logging = [ordered]@{
        script_block_logging = if ($scriptBlock) { $scriptBlock.EnableScriptBlockLogging } else { $null }
        module_logging       = if ($moduleLogging) { $moduleLogging.EnableModuleLogging } else { $null }
        transcription        = if ($transcription) { $transcription.EnableTranscripting } else { $null }
    }
}

$null = Write-AuditFile -Envelope $envelope -OutputDirectory $OutputDirectory -Name "05-eventlog"
