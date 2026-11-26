# Tools Status — Sentinel Local

**Checked:** 2026-11-24  
**Mode:** read-only discovery; nothing was installed or reconfigured.

## Build and runtime tools

| Tool | Status | Version | Notes |
|---|---|---|---|
| Windows 11 Pro | OK | 10.0.26300 x64 | Target platform |
| Rust (rustc) | OK | 1.100.0 | Stable MSVC toolchain |
| Cargo | OK | 1.100.0 | Lockfiles required |
| MSVC C++ build tools | OK | VS Build Tools 18 | `vswhere` confirmed VC tools |
| Bun | OK | 1.4.4 | Frontend package manager |
| Node.js | OK | 26.13.0 | Available fallback |
| npm | OK | 11.20.0 | Not the primary package manager |
| Git | OK | 2.56.0 | Local repository |
| Tauri CLI | OK | 2.12.6 | Local `@tauri-apps/cli` via `bun run tauri`; `cargo tauri` also available |
| WebView2 Runtime | OK | 158.0.4370.33 | Required by Tauri on Windows |

## Security telemetry tools

| Capability | Status | Detail |
|---|---|---|
| Microsoft Defender cmdlets | Available | `Get-MpComputerStatus`, `Get-MpPreference`, `Get-MpThreat`, `Get-MpThreatDetection` |
| Defender operational log | Available and readable | 2,709 records |
| Windows Event Log API | Available | System/Application/Defender/PowerShell/WMI channels readable |
| Security event log | **Permission denied to standard user; elevated read verified** | 25,798 records read and 6,531 stored in the 2026-11-25 elevated run |
| Sysmon service | **Running** | `Sysmon` automatic service; `SysmonDrv` boot-start driver running |
| Sysmon operational channel | **Present; elevated read verified; standard user denied** | 32,112 records read; 100 new events stored in the 2026-11-25 elevated run |
| Sysmon optional feature | **Enabled (WMI)** | `Win32_OptionalFeature` reports `Sysmon` InstallState 1; `Sysmon-Service` InstallState 1; `C:\Windows\System32\sysmon.exe` present |
| Sysmon service feature | **Enabled** | `Sysmon-Service` InstallState 1; service and driver installed by the user |
| Task Scheduler operational log | **Enabled and readable** | 1,316 records; live ingestion verified |
| Audit policy query | **Permission denied** | `auditpol /get` requires elevation |
| BitLocker query | **Permission denied** | No claim about encryption state |
| SMBv1 feature query | **Unavailable** | Requires elevation |
| Windows Firewall cmdlets | Available | All profiles readable |
| `Get-NetTCPConnection` / UDP | Available | 111–112 TCP / 45 UDP across snapshots |
| WMI subscription classes | Available | 1 filter, 1 binding, 0 command/script consumers |

## Deliberate non-actions

The following were **not** executed, by design:

- `sysmon -i`, `sysmon -c`, Sysmon feature enablement
- `Set-MpPreference`, exclusion changes, protection toggles
- `Set-NetFirewallProfile`, `New-NetFirewallRule`
- `auditpol /set`, `wevtutil sl`
- `sc create`, `Register-ScheduledTask`
- Registry writes, service changes, task creation
- Process termination, file deletion/quarantine
- Any network scan, reputation lookup or external telemetry

## Actions required from the user (optional, approval-gated)

These are **not** prerequisites for building or running Sentinel Local in read-only mode. They would improve coverage. Each requires a separate approval after the app presents the exact command, impact and rollback.

1. Run the application elevated (or add the user to Event Log Readers) to read the Security log.
2. Enable the Task Scheduler operational channel if task-change auditing is required.
3. Review the now-running Sysmon service/config and grant channel read access if
   live Sysmon ingestion is required.
4. Review existing Defender exclusions and audit policy with an administrator.

No Windows change by this repository is included in the current build. The
approval package is `docs/approvals/README.md`. Sysmon was activated outside this
repository. On 2026-11-25 an owner-run elevated read-only verification ingested
Sysmon and Security events; the standard-user run still reports those channels
`Unauthorized`, and no permanent ACL or audit-policy change was made.
