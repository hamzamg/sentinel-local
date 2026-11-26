use super::*;

pub fn collect_system_status() -> Result<SystemStatus> {
    let raw = run_powershell(SYSTEM_SCRIPT)?;
    let value: SystemDto = serde_json::from_str(&raw)
        .map_err(|error| SentinelError::Collector(format!("system JSON parse: {error}")))?;
    Ok(SystemStatus {
        os_name: value.os_name.unwrap_or_default(),
        display_version: value.display_version.unwrap_or_default(),
        build: value.build.unwrap_or_default(),
        architecture: value.architecture.unwrap_or_default(),
        uptime_seconds: value.uptime_seconds.unwrap_or_default(),
        user: value.user.unwrap_or_default(),
        is_admin: value.is_admin.unwrap_or(false),
        secure_boot: value.secure_boot,
        uac_enabled: value.uac_enabled,
        sysmon_present: value.sysmon_present.unwrap_or(false),
        security_log_readable: value.security_log_readable.unwrap_or(false),
        timezone: value.timezone.unwrap_or_default(),
        collected_at: now_utc(),
    })
}

#[derive(Debug, Deserialize)]
struct SystemDto {
    os_name: Option<String>,
    display_version: Option<String>,
    build: Option<String>,
    architecture: Option<String>,
    uptime_seconds: Option<i64>,
    user: Option<String>,
    is_admin: Option<bool>,
    secure_boot: Option<bool>,
    uac_enabled: Option<bool>,
    sysmon_present: Option<bool>,
    security_log_readable: Option<bool>,
    timezone: Option<String>,
}

const SYSTEM_SCRIPT: &str = r#"
$os = Get-CimInstance Win32_OperatingSystem -ErrorAction Stop
$versionKey = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -ErrorAction SilentlyContinue
$uac = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' -ErrorAction SilentlyContinue
$secureState = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\State' -Name UEFISecureBootEnabled -ErrorAction SilentlyContinue
$identity = [System.Security.Principal.WindowsIdentity]::GetCurrent()
$principal = New-Object System.Security.Principal.WindowsPrincipal($identity)
$securityReadable = $false
try { $null = Get-WinEvent -LogName Security -MaxEvents 1 -ErrorAction Stop; $securityReadable = $true } catch { }
$sysmon = @(Get-Service -Name 'Sysmon*' -ErrorAction SilentlyContinue)
$out = [ordered]@{
  os_name = [string]$os.Caption
  display_version = if ($versionKey) { [string]$versionKey.DisplayVersion } else { '' }
  build = [string]$os.BuildNumber
  architecture = [string]$os.OSArchitecture
  uptime_seconds = [int64]((Get-Date) - $os.LastBootUpTime).TotalSeconds
  user = [string]$identity.Name
  is_admin = [bool]$principal.IsInRole([System.Security.Principal.WindowsBuiltInRole]::Administrator)
  secure_boot = if ($null -ne $secureState.UEFISecureBootEnabled) { [bool]$secureState.UEFISecureBootEnabled } else { $null }
  uac_enabled = if ($uac) { [bool]$uac.EnableLUA } else { $null }
  sysmon_present = ($sysmon.Count -gt 0)
  security_log_readable = $securityReadable
  timezone = (Get-TimeZone).Id
}
ConvertTo-Json -InputObject $out -Depth 4 -Compress
"#;
