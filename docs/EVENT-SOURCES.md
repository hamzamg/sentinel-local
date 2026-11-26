# Event Sources — Sentinel Local

This document lists the sources the application can read, what each provides, its permission requirements, and its coverage gaps.

## 1. Native event channels

| Channel | Default state on audited host | Used for | Permission |
|---|---|---|---|
| `Security` | Exists; readable when elevated (25,798 records verified); denied to standard user | 4624/4625 logons, 4688 process creation (if auditing), 4719 audit policy change, 1102 log cleared | Administrator or Event Log Readers |
| `System` | Enabled, readable, 15,755 records | Service install/state (7045, 7034/7036), log clear, driver/service errors | Standard user |
| `Application` | Enabled, readable, 38,941 records | Application errors and provider events | Standard user |
| `Microsoft-Windows-Windows Defender/Operational` | Enabled, readable, 2,709 records | Defender detections/status changes (1116/1117) | Standard user |
| `Microsoft-Windows-PowerShell/Operational` | Enabled, readable, 801 records | Script block events when policy enables them | Standard user |
| `Microsoft-Windows-WMI-Activity/Operational` | Enabled, readable, 1,242 records | WMI subscription/activity context | Standard user |
| `Microsoft-Windows-TaskScheduler/Operational` | Enabled and **readable**; live run stored 50 records | Task creation/change events | Standard user on this host; enablement on another host needs approval |
| `Microsoft-Windows-Sysmon/Operational` | **Present; service/driver running; elevated read verified (32,112 records); standard user denied** | Process/network/DNS/registry/file/driver events | Elevation or a reader permission (approval) |
| TerminalServices-LocalSessionManager/Operational | Enabled, readable, 317 records | Session logon context | Standard user |

The application does not enable, resize, clear or reconfigure any channel.

Elevated read-only verification on 2026-11-25 read all listed channels. The
standard-user run still reports Sysmon and Security as `Unauthorized`; Task
Scheduler is readable to the standard user on this host. No ACL, audit policy or
channel configuration was changed.

## 2. Snapshot sources

| Source | Mechanism | Default interval | Coverage limitation |
|---|---|---|---|
| Processes | Toolhelp snapshot + process token/path/creation time | 7s | Misses processes shorter than the interval; command lines only for selected/high-interest processes via fixed CIM adapter |
| Network | `GetExtendedTcpTable` / `GetExtendedUdpTable` | 7s | Misses short connections; no payload |
| Services | Fixed `Win32_Service` CIM query | 60s | Change attribution to a creator is not available without events |
| Scheduled tasks | Fixed `Get-ScheduledTask` query | 300s | Task arguments redacted; action attribution limited |
| Startup | Registry Run/RunOnce + Startup folders | 300s | `.lnk` targets resolved through read-only WScript.Shell; missing targets stay unknown; arguments are not shown |
| Drivers | Fixed `Win32_SystemDriver` query | 300s | Authenticode and publisher checked during snapshot; loaded-but-unlisted drivers may be missed |
| Defender | `Get-MpComputerStatus`, `Get-MpPreference`, `Get-MpThreatDetection`, `Get-MpThreat` | 60s | Read-only; exclusion values hidden; historical records |
| Firewall | Native `INetFwPolicy2` COM policy; PowerShell fallback only | 60s | Read-only; profile-level state only, not rule inventory |

## 3. Sysmon events (when installed with a reviewed config)

| ID | Event | Intended use |
|---|---|---|
| 1 | Process Create | Process identity, command line (redacted), parent chain |
| 3 | Network Connect | Event-driven endpoint correlation; enable selectively due to volume |
| 6 | Driver Load | Driver integrity context |
| 11 | File Create | Limited to selected paths |
| 12–14 | Registry create/set/delete | Run keys and other persistence keys with filters |
| 19–21 | WMI filter/consumer/binding | WMI persistence |
| 22 | DNS Query | Investigation context; volume-dependent |
| 25 | Process Tampering | Tamper context |

Sysmon records events; it does not analyze or block. Sentinel Local parses the schema it observes and does not assume a fixed Sysmon version.

## 4. PowerShell adapters

Adapters are fixed, read-only scripts invoked by Rust with `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command <fixed string>`.

- No command text, path or argument originates from the WebView.
- Output is JSON parsed with size limits and timeouts.
- The `-ExecutionPolicy Bypass` flag is process-local and does not change machine policy.
- Adapters used: system info, services, scheduled tasks, drivers, Defender status.
- Firewall profile state uses the native read-only `INetFwPolicy2` COM API first;
  the PowerShell adapter is only a fallback. The native path avoids thousands of
  self-generated PowerShell 4104 script-block events per hour.
- Authenticode uses `WinVerifyTrust` first, then one fixed `Get-AuthenticodeSignature`
  batch for catalog-signed files. No path or command text comes from the WebView.
- The child PowerShell inherits a sanitized `PSModulePath` so a PowerShell 7
  module path cannot break Windows PowerShell 5.1 module loading.
- PowerShell is not spawned per process on every polling cycle.

## 5. Native event ID mapping

| Event | Kind | Notes |
|---|---|---|
| Security 4624 | `logon_success` | Logon type and account; no credential material |
| Security 4625 | `logon_failed` | Account and failure reason |
| Security 4688 | `process_created_event` | Only when process-creation auditing is enabled |
| Security 4719 | `audit_policy_changed` | High severity |
| Security 1102 | `security_log_cleared` | High severity |
| System 7045 | `service_installed` | Service name/image; creator attribution requires 4697 or Sysmon |
| System 7034/7036 | `service_state_changed` | Context for security-control services |
| System 104 | `log_cleared` | System log |
| Defender 1116/1117 | `defender_detection` | Detection/action context |
| Sysmon 1/3/6/11/12–14/19–21/22/25 | mapped to specific kinds | Only when channel exists |

Unknown events are stored with provider/event ID and a bounded, redacted raw field map. They are not discarded silently.

## 6. Health and coverage reporting

Each source reports:

- `last_success_utc`, `last_attempt_utc`, `consecutive_failures`.
- `state`: Healthy / Degraded / Unauthorized / Disabled / Unavailable / Error.
- `coverage_note`: e.g., "Snapshot only; Sysmon channel unavailable", "Requires elevation".
- `gap_count` and last gap detail for event channels.
- `dropped_events` for the bounded ingestion queue.

The Overview and Data Sources pages show these values. Empty states say "No data collected yet", never fabricated numbers.
