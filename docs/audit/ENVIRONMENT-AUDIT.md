# Environment Audit — Sentinel Local

**Collection date:** 2026-11-24 (UTC)  
**Method:** read-only PowerShell inventory; no Windows setting was changed.  
**Raw evidence:** `reports/initial/raw/` (git-ignored; contains local paths and account names).  
**Sanitized machine summary:** `reports/initial/audit-summary.json`.

> This report separates observed facts from interpretation. The host is **not** declared compromised or clean by this audit. Sentinel Local has not yet been run as a monitoring service at the time of collection.

## 1. Host

| Attribute | Observed value | Source |
|---|---|---|
| OS | Microsoft Windows 11 Pro, version 10.0.26300, build 26300, 64-bit | `Win32_OperatingSystem` |
| CPU | Intel Core i5-7300HQ @ 2.50 GHz, 4 cores / 4 logical processors | `Win32_Processor` |
| RAM | 31.89 GB | `Win32_ComputerSystem` |
| System disk | C: 166.06 GB free of 475.88 GB | `Win32_LogicalDisk` |
| Install date | 2025-08-05 | `Win32_OperatingSystem` |
| Last boot | 2026-11-20 18:31 UTC | `Win32_OperatingSystem` |
| Time zone | W. Europe Standard Time | `Get-TimeZone` |
| PowerShell used for audit | 7.6.10 | `$PSVersionTable` |
| Administrator context | **No** (standard user token) | `WindowsPrincipal.IsInRole` |

The hardware matches the expected Acer Aspire 7 class of machine. The OS build is newer than the original brief assumed; this was verified rather than assumed.

## 2. Toolchain

| Tool | Status | Version |
|---|---|---|
| Rust / Cargo | present | rustc 1.100.0, cargo 1.100.0 |
| Rust target | present | `x86_64-pc-windows-msvc` |
| MSVC C++ build tools | present | Visual Studio Build Tools 18 |
| Bun | present | 1.4.4 |
| Node.js / npm | present | 26.13.0 / 11.20.0 |
| Git | present | 2.56.0.windows.4 |
| Tauri CLI | present | 2.12.6 local CLI (2.12.4 cargo CLI also available) |
| WebView2 Runtime | present | 158.0.4370.33 |
| Sysmon | **running, unreadable** | service/driver running; channel access denied to standard user |
| Windows PowerShell 5.1 | present | used by the fixed read-only adapters |

No tool was installed, upgraded or removed during discovery. The existing stable versions are sufficient to build the Tauri application.

### Follow-up read-only check (2026-11-24)

`Win32_OptionalFeature` reports `Sysmon` InstallState 1 and `Sysmon-Service`
InstallState 1. `C:\Windows\System32\sysmon.exe` is present. The `Sysmon` service
is automatic and running, `SysmonDrv` is a running boot-start driver, and
`C:\Windows\System32\drivers\sysmondrv.sys` exists. The Operational channel exists
but a standard-user read returns `Access is denied`; the app reports
`Unauthorized`. The earlier "absent" wording described the previous observation.
Sysmon was activated outside this repository; no `sysmon -i`, `-c`, `-m` or `-u`
command was run by this agent.

## 3. Hardening posture

| Control | Observed | Interpretation | Confidence |
|---|---|---|---|
| Secure Boot | Enabled | UEFI Secure Boot is active. | High — registry state read successfully |
| UAC | `EnableLUA=1`, admin consent prompt `5`, secure desktop `1` | UAC is enabled with the Windows default consent behavior for non-Windows binaries. | High |
| RDP | `fDenyTSConnections=1` | Inbound Remote Desktop is disabled. | High |
| SMBv1 | Could not be read (requires elevation) | State unknown. No claim is made. | None |
| BitLocker | Could not be read (access denied) | Encryption state unknown. **Not** evidence of missing encryption. | None |
| Windows Update | Service `wuauserv` stopped (manual); latest update KB5137006 installed 2026-11-20 | Service being stopped is normal for a demand-start service. Recent updates are present. No scan was performed. | Medium |
| Hotfix inventory | KB5137006, KB5132057, KB5132056 (2026-11-20); KB5121794 (2026-10-28) | Descriptive only; not a patch-compliance assessment. | Medium |

## 4. Microsoft Defender

| Attribute | Observed |
|---|---|
| Running mode | Normal |
| Antivirus / antispyware | Enabled / Enabled |
| Real-time protection | Enabled |
| Behavior monitoring | Enabled |
| IOAV / on-access protection | Enabled / Enabled |
| Tamper protection | On (`IsTamperProtected=true`) |
| Signature version | 1.463.447.0 (age 0 days at collection) |
| Last quick scan | 2026-11-20 (3 days old) |
| Last full scan | None recorded |
| Cloud block level | 0 |
| MAPS reporting | 2 (advanced) |
| Submit samples consent | 1 |
| PUA protection | 1 |
| Controlled Folder Access | Disabled (0) |
| ASR rules | 0 configured |
| Exclusions | 1 path, 1 extension, 1 process (values intentionally hidden) |

**Defender history:** 5 threat records and 9 detection records were observed. They are PUA classifications (`PUA:Win32/Creprote`, `PUA:Win32/Vigua.A`, `PUA:Win32/Packunwan`, `PUABundler:Win32/FusionCore`, `PUADlManager:Win32/InstallCore`). All entries report `IsActive=false`; one record reports `DidThreatExecute=true` and is also inactive. Remediation actions are recorded as successful.

Interpretation: these are historical potentially-unwanted-application detections, not proof of a current compromise. The execution flag on one inactive PUA warrants review during baseline approval, but no active threat was established by this audit.

## 5. Network posture

- All three Windows Firewall profiles (Domain, Private, Public) are enabled.
- 111–112 TCP connections, 27 listening TCP ports and 45 UDP endpoints were observed across two read-only snapshots.
- No external IP reputation lookup, GeoIP query, port scan, packet capture or payload collection was performed.
- Listening ports and remote endpoints are recorded in raw evidence. Their presence alone does not imply malicious activity.

## 6. Processes, services and persistence

| Category | Count / observation |
|---|---|
| Processes | 275 |
| Services | 309 (running state recorded) |
| Startup entries | 19 raw entries; includes duplicates between `Win32_StartupCommand` and Run keys |
| Non-Microsoft scheduled tasks | 14 (out of the full task inventory) |
| Running drivers | 192 |
| WMI event filters | 1 (`SCM Event Log Filter`), 1 binding, no command/script consumer observed |
| Winlogon shell/userinit | `explorer.exe`, `C:\Windows\system32\userinit.exe,` — standard values |

Observed startup entries include UniGetUI, Firefox, SecurityHealth, Dolby DAX2, PDF24, Seagull printer drivers, Greenshot, Everything, the Edge WebView2 cleanup task, and a TraxPOS shortcut. These are contextual facts only. A startup entry, unsigned binary, or AppData path is not by itself evidence of malware.

One non-Microsoft task literally named `WDCSkipUAC` (under `\WiseCleaner\`) is recorded for user review. The name alone is not evidence of compromise; the task's action, signer and origin should be checked before any conclusion.

The WMI `SCM Event Log Filter` has no command-line or script consumer in this inventory. It should be compared against a known-good baseline before being treated as suspicious.

## 7. Event log and telemetry coverage

| Channel | Exists | Enabled | Readable as standard user | Records | Max size |
|---|---|---|---|---|---|
| Security | Yes (lookup denied) | Unknown | **No** — elevation required | Unknown | Unknown |
| System | Yes | Yes | Yes | 15,755 | 20 MiB |
| Application | Yes | Yes | Yes | 38,941 | 20 MiB |
| Microsoft-Windows-Sysmon/Operational | Yes | Unknown | **No** — access denied | Unknown | Unknown |
| Microsoft-Windows-Windows Defender/Operational | Yes | Yes | Yes | 2,709 | 16 MiB |
| Microsoft-Windows-PowerShell/Operational | Yes | Yes | Yes | 801 | 15 MiB |
| Microsoft-Windows-TaskScheduler/Operational | Yes | **No** | No | — | 10 MiB |
| Microsoft-Windows-WMI-Activity/Operational | Yes | Yes | Yes | 1,242 | 1 MiB |
| TerminalServices-LocalSessionManager/Operational | Yes | Yes | Yes | 317 | 1 MiB |

- **Sysmon is running but its channel is unauthorized**: service, boot-start driver and channel exist; standard-user reads fail. `Get-WindowsOptionalFeature` still requires elevation. No `sysmon -i`, `sysmon -c`, `sysmon -m` or `sysmon -u` was attempted by this agent.
- **Audit policy could not be read** as a standard user (`auditpol /get` returned privilege error 0x522). No policy was changed.
- PowerShell ScriptBlock/Module logging and transcription policy values were not present / could not be confirmed.
- The Security channel is the primary source for logon, audit-policy and log-clearing events. Without elevation or Event Log Readers membership, the application must show that source as **permission denied**, not "healthy".

## 8. Coverage gaps and consequences

1. **Sysmon channel unauthorized**: the service/driver are running, but no event-driven process-create, network-connect, DNS, registry or driver-load stream is readable to the standard user. The app uses periodic snapshots and readable native event logs, with explicitly lower confidence.
2. **Security log unreadable without elevation**: failed logons, explicit credential use, audit policy changes and log clearing cannot be monitored in the default standard-user runtime.
3. **Task Scheduler operational log disabled**: task creation/change events are unavailable; task changes rely on polling.
4. **Audit policy unknown**: we cannot assert which native security events will be generated.
5. **Polling misses short-lived connections and processes**: snapshots do not guarantee complete coverage.
6. **No packet capture / TLS inspection / memory inspection**: by design.

**Follow-up (2026-11-25):** Task Scheduler Operational is now enabled and readable by the standard user. A 40-second isolated run stored 50 records and reported the source `Healthy`; the table above records the earlier 2026-11-24 state. Sysmon and Security remain unreadable to the standard user.

## 9. What this audit does **not** conclude

- It does not prove the machine is free of malware.
- It does not prove the machine is compromised.
- It does not validate every startup entry, driver, service, task or network endpoint.
- It does not assess patch compliance beyond listing recent hotfixes.
- It does not read BitLocker, SMBv1 or audit policy state where privileges were insufficient.
- It does not attribute the observed PUA history to a current user action or actor.

## 10. Evidence index

| File | Contents |
|---|---|
| `reports/initial/audit-summary.json` | Sanitized counts and statuses |
| `reports/initial/raw/00-environment.json` | OS/toolchain raw detail |
| `reports/initial/raw/01-system.json` | Identity groups, UAC, Secure Boot, hotfixes |
| `reports/initial/raw/02-defender.json` | Defender status, preferences, detection history |
| `reports/initial/raw/03-network.json` | Firewall, TCP/UDP, interfaces |
| `reports/initial/raw/04-persistence.json` | Process/service/startup/task/driver/WMI inventory |
| `reports/initial/raw/05-eventlog.json` | Channel state, audit-policy attempt, Sysmon discovery |

Raw files must be treated as local sensitive telemetry and are excluded from version control.
