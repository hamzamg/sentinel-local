use super::*;

pub fn collect_tasks() -> Result<Vec<ScheduledTaskInfo>> {
    let raw = run_powershell(TASK_SCRIPT)?;
    let items: Vec<TaskDto> = parse_json_items(&raw)?;
    let now = now_utc();
    let mut result = Vec::with_capacity(items.len());
    for item in items {
        let task_path = item.task_path.unwrap_or_default();
        let task_name = item.task_name.unwrap_or_else(|| "unknown-task".into());
        let actions = item.actions.unwrap_or_default();
        let mut action_paths = Vec::new();
        let mut action_summaries = Vec::new();
        for action in &actions {
            if let Some(execute) = action
                .execute
                .as_deref()
                .filter(|value| !value.trim().is_empty())
            {
                let expanded = expand_env_vars(execute.trim().trim_matches('"'));
                action_paths.push(expanded.clone());
                if action.has_arguments.unwrap_or(false) {
                    action_summaries.push(format!("{expanded} [arguments hidden]"));
                } else {
                    action_summaries.push(expanded);
                }
            }
        }
        action_paths.sort();
        action_paths.dedup();
        let mut triggers: Vec<String> = item
            .triggers
            .unwrap_or_default()
            .into_iter()
            .flatten()
            .filter(|value| !value.trim().is_empty())
            .collect();
        triggers.sort();
        triggers.dedup();
        result.push(ScheduledTaskInfo {
            task_key: format!("{task_path}{task_name}"),
            task_path,
            task_name,
            state: item.state.unwrap_or_default(),
            author: item.author,
            principal: item.principal,
            run_level: item.run_level,
            action_paths,
            action_summaries,
            triggers,
            last_run: item.last_run.as_deref().and_then(parse_db_time),
            next_run: item.next_run.as_deref().and_then(parse_db_time),
            last_result: item.last_result,
            signature: SignatureInfo::unknown("signature pending batch check"),
            first_seen: now,
            last_seen: now,
            is_new: false,
        });
    }
    let mut signature_paths = Vec::new();
    for task in &result {
        if let Some(path) = task
            .action_paths
            .iter()
            .map(PathBuf::from)
            .find(|path| path.is_file())
        {
            signature_paths.push(path);
        }
    }
    let signatures = verify_signatures_cached(&signature_paths);
    for task in &mut result {
        task.signature = task
            .action_paths
            .iter()
            .map(PathBuf::from)
            .find(|path| path.is_file())
            .and_then(|path| signatures.get(&path).cloned())
            .unwrap_or_else(|| {
                SignatureInfo::unknown("task action path is unavailable or not a file")
            });
    }
    Ok(result)
}

#[derive(Debug, Deserialize)]
struct ActionDto {
    #[serde(default)]
    execute: Option<String>,
    #[serde(default)]
    has_arguments: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct TaskDto {
    task_path: Option<String>,
    task_name: Option<String>,
    state: Option<String>,
    author: Option<String>,
    principal: Option<String>,
    run_level: Option<String>,
    #[serde(default)]
    actions: Option<Vec<ActionDto>>,
    #[serde(default)]
    triggers: Option<Vec<Option<String>>>,
    last_run: Option<String>,
    next_run: Option<String>,
    last_result: Option<i64>,
}

const TASK_SCRIPT: &str = r#"
$items = @(Get-ScheduledTask -ErrorAction SilentlyContinue | Where-Object {
    $_.TaskPath -notlike '\Microsoft\Windows\*' -and $_.TaskPath -notlike '\Microsoft\Office\*'
  } | ForEach-Object {
    $info = Get-ScheduledTaskInfo -TaskName $_.TaskName -TaskPath $_.TaskPath -ErrorAction SilentlyContinue
    [pscustomobject]@{
      task_path = $_.TaskPath
      task_name = $_.TaskName
      state = $_.State.ToString()
      author = $_.Author
      principal = if ($_.Principal) { $_.Principal.UserId } else { $null }
      run_level = if ($_.Principal) { $_.Principal.RunLevel.ToString() } else { $null }
      actions = @($_.Actions | ForEach-Object {
        [pscustomobject]@{
          execute = $_.Execute
          has_arguments = -not [string]::IsNullOrWhiteSpace($_.Arguments)
        }
      })
      triggers = @($_.Triggers | ForEach-Object { $_.CimClass.CimClassName })
      last_run = if ($info -and $info.LastRunTime -and $info.LastRunTime.Year -gt 2000) {
        $info.LastRunTime.ToUniversalTime().ToString('o')
      } else { $null }
      next_run = if ($info -and $info.NextRunTime -and $info.NextRunTime.Year -gt 2000) {
        $info.NextRunTime.ToUniversalTime().ToString('o')
      } else { $null }
      last_result = if ($info) { [int64]$info.LastTaskResult } else { $null }
    }
  })
ConvertTo-Json -InputObject $items -Depth 6 -Compress
"#;
