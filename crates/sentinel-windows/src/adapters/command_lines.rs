use super::*;

pub fn collect_command_lines(pids: &[u32]) -> Result<HashMap<u32, String>> {
    let mut bounded: Vec<u32> = pids.iter().copied().take(256).collect();
    bounded.sort_unstable();
    bounded.dedup();
    if bounded.is_empty() {
        return Ok(HashMap::new());
    }
    let ids = bounded
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let script = COMMAND_LINE_SCRIPT.replace("__PIDS__", &ids);
    let raw = run_powershell(&script)?;
    let items: Vec<CommandLineDto> = parse_json_items(&raw)?;
    let mut result = HashMap::new();
    for item in items {
        if let Some(command) = item.command_line.filter(|value| !value.trim().is_empty()) {
            result.insert(item.pid, redact_text(&command));
        }
    }
    Ok(result)
}

pub fn parse_command_line(command: Option<&str>) -> (Option<String>, Option<String>) {
    let Some(command) = command.map(str::trim).filter(|value| !value.is_empty()) else {
        return (None, None);
    };
    let executable = extract_executable(command);
    let redacted = redact_text(command);
    (
        executable.map(|value| expand_env_vars(&value)),
        Some(redacted),
    )
}

fn extract_executable(command: &str) -> Option<String> {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"')
        && let Some(end) = rest.find('"')
    {
        return Some(rest[..end].to_string());
    }
    let lower = command.to_ascii_lowercase();
    if let Some(marker) = lower.find(".exe") {
        let end = marker + 4;
        let candidate = command[..end].trim().trim_matches('"');
        if Path::new(candidate).is_file() {
            return Some(candidate.to_string());
        }
    }
    command
        .split_whitespace()
        .next()
        .map(|value| value.trim_matches('"').to_string())
}

#[derive(Debug, Deserialize)]
struct CommandLineDto {
    #[serde(default)]
    pid: u32,
    command_line: Option<String>,
}

const COMMAND_LINE_SCRIPT: &str = r#"
$ids = @(__PIDS__)
$items = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object {
  $ids -contains [int]$_.ProcessId
} | ForEach-Object {
  [pscustomobject]@{
    pid = [int]$_.ProcessId
    command_line = $_.CommandLine
  }
})
ConvertTo-Json -InputObject $items -Depth 3 -Compress
"#;
