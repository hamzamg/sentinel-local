# Data Flow — Sentinel Local

## 1. High-level flow

```text
Windows APIs ─┐
Event Logs ───┼─→ collect (Rust, read-only) ─→ normalize ─→ redact ─→ persist (SQLite)
PowerShell ───┤                                                     │
Sysmon XML ───┘                                                     ├─→ rule engine
                                                                    ├─→ dedup/alerts
                                                                    ├─→ UI queries
                                                                    └─→ reports/exports
```

There is no external network flow. The Tauri window uses local IPC only.

## 2. Source-by-source flow

| Source | Collector | Raw shape | Normalized output | Sensitivity |
|---|---|---|---|---|
| Process snapshot | Windows Toolhelp + process token + path/creation time | `ProcessInfo` | `ProcessFact` new/changed | Paths, user, redacted command line |
| Network snapshot | `GetExtendedTcpTable` / UDP tables | endpoint rows | `NetworkFact` first seen | Local/remote IPs and ports |
| Services | Fixed `Get-CimInstance Win32_Service` adapter | JSON | `ServiceFact` new/changed | Service path/account |
| Scheduled tasks | Fixed `Get-ScheduledTask` adapter | JSON | `TaskFact` new/changed | Task action path, principal |
| Startup | Registry read + startup folders | entries | `StartupFact` new/changed | Executable path |
| Drivers | Fixed `Get-CimInstance Win32_SystemDriver` adapter | JSON | `DriverFact` new/changed | Driver path |
| Defender | Fixed Defender cmdlets (read-only) | JSON | `DefenderStatusEvent` change | Exclusions counts only |
| Event logs | `EvtQuery`/`EvtNext`/`EvtRender` | XML | `NormalizedEvent` | Event fields; redacted |
| Sysmon | Same event log path, when present | XML | `NormalizedEvent` | Sysmon fields; redacted |

## 3. Redaction points

Redaction happens **before persistence**, not only in the UI:

1. Command lines, task arguments, service command lines and PowerShell script text are scanned for:
   - `password=`, `passwd=`, `pwd=`, `token=`, `secret=`, `api_key=`, `apikey=`, `authorization:`, `bearer`, `cookie:`
   - connection strings, `--password`, `-p <value>` (best effort), AWS/GitHub-style tokens, JWT-like strings
2. Matched values are replaced with `[REDACTED]`; the key remains for context.
3. Full command lines are never included in alerts, daily reports or JSON exports by default. The redacted form is available in the process/alerts detail views.
4. Defender exclusion values and WMI consumer bodies are not stored.
5. Evidence exports require a preview and explicit user action.

## 4. Identity and deduplication

- Authenticode/publisher and resolved shortcut targets are metadata. They are
  context, not trust verdicts, and are cached for bounded snapshot cost.
- Process identity: `process_guid` when Sysmon provides it; otherwise `pid + creation_time + boot_id`. PID alone is never used as an identity.
- Network identity: `(pid, creation_time, protocol, local_addr, local_port, remote_addr, remote_port)`.
- Snapshot entity key: normalized item type + path/name identity.
- Event key: channel + record ID (or Sysmon event record ID). Re-ingestion is idempotent.
- Alert dedup key: `rule_id + entity_key + stable_context`. Repeats inside six hours update the existing open alert rather than creating a new one.

## 5. Checkpoints and gaps

- Each readable channel stores `last_record_id`, `updated_at`, `last_error`, `gap_count`.
- New batch → write events → commit → update checkpoint. The checkpoint is never advanced before a successful commit.
- If the checkpoint is ahead of the newest record (log clear/rollover), the collector:
  1. records a gap with the old and new record IDs,
  2. re-reads a bounded recent window,
  3. marks the source `Degraded` until a clean cycle.
- Event records that fail normalization are counted and surfaced as health errors; they are not silently dropped.

## 6. Reports

```text
DB queries (UTC day/week boundaries converted to local reporting period)
  → aggregate counts, alert summary, changes, source health, errors
  → redact
  → Markdown + JSON in %LOCALAPPDATA%\local.sentinel.monitor\reports\
```

Report files never contain raw command lines, Defender exclusion paths or WMI consumer bodies. They do include process names, redacted paths and alert evidence summaries.

## 7. Retention and deletion

- Default retention: 30 days for observations/events/network.
- Open alerts and their evidence are exempt until resolved/false-positive and the retention age passes.
- Baseline versions and audit log are retained (small), unless the user resets local data.
- Backup: a consistent SQLite backup file in the app data folder; verify with `PRAGMA integrity_check` before presenting success.
- Restore: only from a user-selected file inside the app data exports/backups area, after confirmation. The app does not modify Windows settings.

## 8. What never flows

- No telemetry to any server.
- No VirusTotal, GeoIP, IP reputation or LLM calls.
- No screenshots, keylogs, clipboard, browser data, cookies, tokens or file contents.
- No packet payloads, TLS plaintext or memory dumps.
- No raw SQL or arbitrary paths from the WebView.
