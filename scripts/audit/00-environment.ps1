# Sentinel Local - environment discovery (read-only).
# Detects OS and build tooling without installing or changing anything.

param(
    [Parameter(Mandatory = $true)][string]$OutputDirectory
)

. "$PSScriptRoot/Common.ps1"

$envelope = New-AuditEnvelope -Module "environment" -Description "OS and build toolchain discovery"

Invoke-AuditStep -Envelope $envelope -Context "operating-system" -Action {
    $os = Get-CimInstance -ClassName Win32_OperatingSystem -ErrorAction Stop
    $cs = Get-CimInstance -ClassName Win32_ComputerSystem -ErrorAction Stop
    $cpu = Get-CimInstance -ClassName Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1
    $systemDrive = $env:SystemDrive
    $disk = Get-CimInstance -ClassName Win32_LogicalDisk -Filter "DeviceID='$systemDrive'" -ErrorAction SilentlyContinue | Select-Object -First 1

    $envelope.data.os = [ordered]@{
        caption           = $os.Caption
        version           = $os.Version
        build_number      = $os.BuildNumber
        architecture      = $os.OSArchitecture
        install_date      = if ($os.InstallDate) { $os.InstallDate.ToUniversalTime().ToString("o") } else { $null }
        last_boot_utc     = if ($os.LastBootUpTime) { $os.LastBootUpTime.ToUniversalTime().ToString("o") } else { $null }
        uptime_hours      = if ($os.LastBootUpTime) { [math]::Round(((Get-Date) - $os.LastBootUpTime).TotalHours, 2) } else { $null }
        total_memory_gb   = [math]::Round($cs.TotalPhysicalMemory / 1GB, 2)
        cpu_name          = if ($cpu) { $cpu.Name } else { $null }
        cpu_cores         = if ($cpu) { $cpu.NumberOfCores } else { $null }
        cpu_logical       = if ($cpu) { $cpu.NumberOfLogicalProcessors } else { $null }
        system_drive_free_gb = if ($disk) { [math]::Round($disk.FreeSpace / 1GB, 2) } else { $null }
        system_drive_total_gb = if ($disk) { [math]::Round($disk.Size / 1GB, 2) } else { $null }
        timezone          = (Get-TimeZone).Id
    }
}

Invoke-AuditStep -Envelope $envelope -Context "shell" -Action {
    $currentPolicy = Get-ExecutionPolicy -Scope CurrentUser -ErrorAction SilentlyContinue
    $envelope.data.powershell = [ordered]@{
        version         = $PSVersionTable.PSVersion.ToString()
        edition         = $PSVersionTable.PSEdition
        execution_policy_effective = if ($null -ne $currentPolicy) { $currentPolicy.ToString() } else { "Unrestricted (default)" }
    }
}

Invoke-AuditStep -Envelope $envelope -Context "toolchain" -Action {
    $envelope.data.toolchain = [ordered]@{
        rustc         = Get-CommandVersion -Name "rustc"
        cargo         = Get-CommandVersion -Name "cargo"
        bun           = Get-CommandVersion -Name "bun"
        node          = Get-CommandVersion -Name "node"
        npm           = Get-CommandVersion -Name "npm"
        git           = Get-CommandVersion -Name "git"
        tauri_cli     = Get-CommandVersion -Name "cargo-tauri"
        rustup        = Get-CommandVersion -Name "rustup"
    }

    $installedTargets = @()
    if (Get-Command rustup -ErrorAction SilentlyContinue) {
        $installedTargets = @(& rustup target list --installed 2>$null)
    }
    $envelope.data.toolchain.rust_targets = $installedTargets

    $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path -LiteralPath $vswhere) {
        $vsPaths = @(& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null)
        $envelope.data.toolchain.msvc_build_tools = [ordered]@{
            present = $vsPaths.Count -gt 0
            paths   = $vsPaths
        }
    }
    else {
        $envelope.data.toolchain.msvc_build_tools = [ordered]@{ present = $false; paths = @(); note = "vswhere.exe not found" }
    }
}

Invoke-AuditStep -Envelope $envelope -Context "webview2" -Action {
    $keys = @(
        "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
        "HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
    )
    $versions = @()
    foreach ($key in $keys) {
        $entry = Get-ItemProperty -Path $key -ErrorAction SilentlyContinue
        if ($entry -and $entry.pv) { $versions += $entry.pv }
    }
    $envelope.data.webview2 = [ordered]@{
        present = $versions.Count -gt 0
        versions = $versions
    }
}

Invoke-AuditStep -Envelope $envelope -Context "network-offline-check" -Action {
    # Records only local configuration; performs no internet request.
    $envelope.data.network_context = [ordered]@{
        adapters = @(Get-NetAdapter -ErrorAction SilentlyContinue | Select-Object Name, InterfaceDescription, Status, LinkSpeed)
    }
}

$null = Write-AuditFile -Envelope $envelope -OutputDirectory $OutputDirectory -Name "00-environment"
