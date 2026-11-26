# Sentinel Local - system and hardening posture (read-only).

param(
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)

. "$PSScriptRoot/Common.ps1"

$envelope = New-AuditEnvelope -Module "system" -Description "OS hardening posture, UAC, Secure Boot and update state"

Invoke-AuditStep -Envelope $envelope -Context "identity-and-groups" -Action {
    $identity = [System.Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object System.Security.Principal.WindowsPrincipal($identity)
    $groupNames = @()
    foreach ($group in $identity.Groups) {
        try {
            $groupNames += $group.Translate([System.Security.Principal.NTAccount]).Value
        }
        catch {
            $groupNames += $group.Value
        }
    }
    $envelope.data.identity = [ordered]@{
        is_administrator_context = $principal.IsInRole([System.Security.Principal.WindowsBuiltInRole]::Administrator)
        elevation_type           = $identity.ImpersonationLevel.ToString()
        groups                   = @($groupNames | Sort-Object -Unique)
    }
}

Invoke-AuditStep -Envelope $envelope -Context "uac" -Action {
    $path = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System"
    $values = Get-ItemProperty -Path $path -ErrorAction Stop
    $envelope.data.uac = [ordered]@{
        enable_lua                    = $values.EnableLUA
        consent_prompt_behavior_admin = $values.ConsentPromptBehaviorAdmin
        prompt_on_secure_desktop      = $values.PromptOnSecureDesktop
        enable_installer_detection    = $values.EnableInstallerDetection
        enable_virtualization         = $values.EnableVirtualization
        source                        = "HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System (read-only)"
    }
}

Invoke-AuditStep -Envelope $envelope -Context "secure-boot" -Action {
    $statePath = "HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\State"
    $state = Get-ItemProperty -Path $statePath -ErrorAction SilentlyContinue
    $enabled = $null
    if ($state -and $null -ne $state.UEFISecureBootEnabled) {
        $enabled = [bool]$state.UEFISecureBootEnabled
    }
    $envelope.data.secure_boot = [ordered]@{
        state_readable = $null -ne $enabled
        enabled        = $enabled
        note           = if ($null -eq $enabled) { "Secure Boot state key unavailable (legacy BIOS or unsupported platform)." } else { $null }
    }
}

Invoke-AuditStep -Envelope $envelope -Context "windows-update" -Action {
    $hotfixes = @(
        Get-CimInstance -ClassName Win32_QuickFixEngineering -ErrorAction SilentlyContinue |
            Sort-Object -Property InstalledOn -Descending |
            Select-Object -First 10 HotFixID, Description, InstalledOn
    )
    $wuService = Get-Service -Name wuauserv -ErrorAction SilentlyContinue
    $envelope.data.windows_update = [ordered]@{
        recent_hotfixes = $hotfixes
        wuauserv_status = if ($wuService) { $wuService.Status.ToString() } else { "not found" }
        note            = "This is a descriptive inventory only; no update scan or installation was performed."
    }
}

Invoke-AuditStep -Envelope $envelope -Context "remote-access" -Action {
    $rdp = Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control\Terminal Server" -Name "fDenyTSConnections" -ErrorAction SilentlyContinue
    $smb1 = $null
    if (Get-Command Get-WindowsOptionalFeature -ErrorAction SilentlyContinue) {
        try {
            $feature = Get-WindowsOptionalFeature -Online -FeatureName SMB1Protocol -ErrorAction Stop
            $smb1 = $feature.State.ToString()
        }
        catch {
            $smb1 = "unavailable (requires elevation or feature missing)"
        }
    }
    $envelope.data.remote_access = [ordered]@{
        rdp_deny_connections = if ($rdp) { $rdp.fDenyTSConnections } else { $null }
        smb1_feature_state   = $smb1
    }
}

Invoke-AuditStep -Envelope $envelope -Context "bitlocker" -Action {
    if (Get-Command Get-BitLockerVolume -ErrorAction SilentlyContinue) {
        $volumes = @(Get-BitLockerVolume -ErrorAction Stop | Select-Object MountPoint, VolumeStatus, ProtectionStatus, EncryptionPercentage)
        $envelope.data.bitlocker = [ordered]@{ available = $true; volumes = $volumes }
    }
    else {
        $envelope.data.bitlocker = [ordered]@{ available = $false; note = "BitLocker cmdlets unavailable" }
    }
}

$null = Write-AuditFile -Envelope $envelope -OutputDirectory $OutputDirectory -Name "01-system"
