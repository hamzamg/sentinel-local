use super::*;

pub fn collect_drivers() -> Result<Vec<DriverInfo>> {
    let raw = run_powershell(DRIVER_SCRIPT)?;
    let items: Vec<DriverDto> = parse_json_items(&raw)?;
    let now = now_utc();
    let mut result = Vec::with_capacity(items.len());
    for item in items {
        let name = item.name.unwrap_or_else(|| "unknown-driver".into());
        let image_path = item
            .path
            .as_deref()
            .map(expand_env_vars)
            .filter(|value| !value.trim().is_empty());
        result.push(DriverInfo {
            name,
            display_name: item.display_name.unwrap_or_default(),
            state: item.state.unwrap_or_default(),
            start_mode: item.start_mode.unwrap_or_default(),
            image_path,
            signature: SignatureInfo::unknown("signature pending batch check"),
            first_seen: now,
            last_seen: now,
            is_new: false,
        });
    }
    let paths = result
        .iter()
        .filter_map(|item| item.image_path.as_deref())
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let signatures = verify_signatures_cached(&paths);
    for item in &mut result {
        item.signature = item
            .image_path
            .as_deref()
            .map(PathBuf::from)
            .and_then(|path| signatures.get(&path).cloned())
            .unwrap_or_else(|| {
                SignatureInfo::unknown("driver image path is unavailable or not a file")
            });
    }
    Ok(result)
}

#[derive(Debug, Deserialize)]
struct DriverDto {
    name: Option<String>,
    display_name: Option<String>,
    state: Option<String>,
    start_mode: Option<String>,
    path: Option<String>,
}

const DRIVER_SCRIPT: &str = r#"
$items = @(Get-CimInstance Win32_SystemDriver -ErrorAction Stop | ForEach-Object {
  [pscustomobject]@{
    name = $_.Name
    display_name = $_.DisplayName
    state = $_.State
    start_mode = $_.StartMode
    path = $_.PathName
  }
})
ConvertTo-Json -InputObject $items -Depth 4 -Compress
"#;
