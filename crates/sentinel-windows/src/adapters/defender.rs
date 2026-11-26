use super::*;

pub fn collect_defender() -> Result<DefenderStatus> {
    let raw = run_powershell(DEFENDER_SCRIPT)?;
    let value: DefenderDto = serde_json::from_str(&raw)
        .map_err(|error| SentinelError::Collector(format!("Defender JSON parse: {error}")))?;
    let now = now_utc();
    Ok(DefenderStatus {
        available: value.available,
        running_mode: value.running_mode,
        antivirus_enabled: value.antivirus_enabled,
        real_time_protection_enabled: value.real_time_protection_enabled,
        behavior_monitoring_enabled: value.behavior_monitoring_enabled,
        tamper_protected: value.tamper_protected,
        signature_version: value.signature_version,
        signature_age_days: value.signature_age_days,
        quick_scan_age_days: value.quick_scan_age_days,
        last_quick_scan: value.last_quick_scan.as_deref().and_then(parse_db_time),
        last_full_scan: value.last_full_scan.as_deref().and_then(parse_db_time),
        cloud_block_level: value.cloud_block_level,
        maps_reporting: value.maps_reporting,
        pua_protection: value.pua_protection,
        controlled_folder_access: value.controlled_folder_access,
        asr_rule_count: value.asr_rule_count,
        exclusion_path_count: value.exclusion_path_count,
        exclusion_extension_count: value.exclusion_extension_count,
        exclusion_process_count: value.exclusion_process_count,
        threats: value
            .threats
            .into_iter()
            .map(|threat| DefenderThreat {
                name: threat.name,
                severity_id: threat.severity_id,
                is_active: threat.is_active,
                did_execute: threat.did_execute,
                last_detection: None,
            })
            .collect(),
        detections_count: value.detections_count,
        collected_at: now,
        error: value.error,
    })
}

#[derive(Debug, Deserialize)]
struct DefenderThreatDto {
    #[serde(default)]
    name: String,
    severity_id: Option<i64>,
    #[serde(default)]
    is_active: bool,
    #[serde(default)]
    did_execute: bool,
}

#[derive(Debug, Deserialize)]
struct DefenderDto {
    #[serde(default)]
    available: bool,
    #[serde(default)]
    running_mode: String,
    #[serde(default)]
    antivirus_enabled: bool,
    #[serde(default)]
    real_time_protection_enabled: bool,
    #[serde(default)]
    behavior_monitoring_enabled: bool,
    #[serde(default)]
    tamper_protected: bool,
    #[serde(default)]
    signature_version: String,
    #[serde(default)]
    signature_age_days: i64,
    #[serde(default)]
    quick_scan_age_days: i64,
    last_quick_scan: Option<String>,
    last_full_scan: Option<String>,
    #[serde(default)]
    cloud_block_level: i64,
    #[serde(default)]
    maps_reporting: i64,
    #[serde(default)]
    pua_protection: i64,
    #[serde(default)]
    controlled_folder_access: i64,
    #[serde(default)]
    asr_rule_count: i64,
    #[serde(default)]
    exclusion_path_count: i64,
    #[serde(default)]
    exclusion_extension_count: i64,
    #[serde(default)]
    exclusion_process_count: i64,
    #[serde(default)]
    threats: Vec<DefenderThreatDto>,
    #[serde(default)]
    detections_count: i64,
    error: Option<String>,
}

const DEFENDER_SCRIPT: &str = r#"
$out = [ordered]@{
  available = $true
  running_mode = ''
  antivirus_enabled = $false
  real_time_protection_enabled = $false
  behavior_monitoring_enabled = $false
  tamper_protected = $false
  signature_version = ''
  signature_age_days = 0
  quick_scan_age_days = 0
  last_quick_scan = $null
  last_full_scan = $null
  cloud_block_level = 0
  maps_reporting = 0
  pua_protection = 0
  controlled_folder_access = 0
  asr_rule_count = 0
  exclusion_path_count = 0
  exclusion_extension_count = 0
  exclusion_process_count = 0
  threats = @()
  detections_count = 0
  error = $null
}
try {
  $status = Get-MpComputerStatus -ErrorAction Stop
  $out.running_mode = [string]$status.AMRunningMode
  $out.antivirus_enabled = [bool]$status.AntivirusEnabled
  $out.real_time_protection_enabled = [bool]$status.RealTimeProtectionEnabled
  $out.behavior_monitoring_enabled = [bool]$status.BehaviorMonitorEnabled
  $out.tamper_protected = [bool]$status.IsTamperProtected
  $out.signature_version = [string]$status.AntivirusSignatureVersion
  $out.signature_age_days = [int64]$status.AntivirusSignatureAge
  $out.quick_scan_age_days = [int64]$status.QuickScanAge
  if ($status.QuickScanStartTime) { $out.last_quick_scan = $status.QuickScanStartTime.ToUniversalTime().ToString('o') }
  if ($status.FullScanStartTime) { $out.last_full_scan = $status.FullScanStartTime.ToUniversalTime().ToString('o') }
} catch {
  $out.available = $false
  $out.error = $_.Exception.Message
}
try {
  $prefs = Get-MpPreference -ErrorAction Stop
  $out.cloud_block_level = [int64]$prefs.CloudBlockLevel
  $out.maps_reporting = [int64]$prefs.MAPSReporting
  $out.pua_protection = [int64]$prefs.PUAProtection
  $out.controlled_folder_access = [int64]$prefs.EnableControlledFolderAccess
  $out.asr_rule_count = if ($prefs.AttackSurfaceReductionRules_Ids) { @($prefs.AttackSurfaceReductionRules_Ids).Count } else { 0 }
  $out.exclusion_path_count = if ($prefs.ExclusionPath) { @($prefs.ExclusionPath).Count } else { 0 }
  $out.exclusion_extension_count = if ($prefs.ExclusionExtension) { @($prefs.ExclusionExtension).Count } else { 0 }
  $out.exclusion_process_count = if ($prefs.ExclusionProcess) { @($prefs.ExclusionProcess).Count } else { 0 }
} catch {
  if (-not $out.error) { $out.error = $_.Exception.Message }
}
try {
  $out.threats = @(Get-MpThreat -ErrorAction SilentlyContinue | Select-Object -First 20 | ForEach-Object {
    [pscustomobject]@{
      name = [string]$_.ThreatName
      severity_id = if ($null -ne $_.SeverityID) { [int64]$_.SeverityID } else { $null }
      is_active = [bool]$_.IsActive
      did_execute = [bool]$_.DidThreatExecute
    }
  })
} catch { }
try {
  $out.detections_count = @(Get-MpThreatDetection -ErrorAction SilentlyContinue).Count
} catch { }
ConvertTo-Json -InputObject $out -Depth 6 -Compress
"#;
