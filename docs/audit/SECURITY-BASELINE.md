# Security Baseline — Sentinel Local

**Baseline version:** `BL-2026-11-24-01`  
**State:** `Initial / Unreviewed`  
**Collected:** 2026-11-24 (UTC)  
**Host:** Windows 11 Pro, build 26300, x64

This is the first observed baseline. It is **not** a list of trusted software. Items are recorded so later changes can be explained by evidence; they are not implicitly approved.

## 1. Baseline summary

| Area | Baseline observation | Status |
|---|---|---|
| Defender | Normal mode, real-time and behavior protection on, tamper protection on, signatures current (0 days) | Healthy at observation |
| Defender history | 5 inactive PUA records, 9 detections, actions recorded successful | Requires review, no active threat established |
| Firewall | Domain, Private and Public profiles enabled | Healthy at observation |
| Secure Boot | Enabled | Healthy at observation |
| UAC | Enabled, default admin consent behavior | Healthy at observation |
| RDP | Inbound disabled | Reduced exposure |
| Security log | Not readable without elevation | **Coverage gap** |
| Sysmon | Service/driver running; Operational channel unreadable to standard user | **Coverage gap** |
| Task Scheduler operational log | Disabled | **Coverage gap** |
| Audit policy | Unreadable without elevation | **Unknown** |
| BitLocker / SMBv1 | Unreadable without elevation | **Unknown** |
| Process inventory | 275 processes | Snapshot |
| Service inventory | 309 services | Snapshot |
| Startup entries | 19 raw entries (deduplicated set to be reviewed) | Snapshot / unreviewed |
| Scheduled tasks | 14 non-Microsoft tasks | Snapshot / unreviewed |
| Running drivers | 192 | Snapshot |
| WMI subscriptions | 1 filter (`SCM Event Log Filter`), no command/script consumer observed | Requires review |
| Listening TCP ports | 27 | Snapshot |

## 2. Items explicitly marked for review

These are review candidates, not findings of compromise:

1. Historical PUA detections, including one inactive record with `DidThreatExecute=true`.
2. Defender exclusions (1 path, 1 extension, 1 process). Values were not exported. Confirm each exclusion is intentional and attributable.
3. Non-Microsoft scheduled tasks, including `\WiseCleaner\WDCSkipUAC`; verify action, signer and origin.
4. Startup items that point to user-writable or third-party locations. Confirm the publisher and purpose.
5. Drivers loaded from `DriverStore` are not inherently suspicious; compare new drivers against this baseline.
6. The single WMI event filter and binding. Confirm it belongs to a known component.

## 3. Coverage statement

With the current standard-user runtime and an active Sysmon service whose channel is unreadable:

- **Strong**: periodic process, service, startup, task, driver, listening/connected socket snapshots; Defender status; System/Application/Defender/PowerShell/WMI event logs.
- **Partial**: change detection between snapshots, short-lived processes and connections, scheduled-task changes, startup changes.
- **Weak / unavailable**: failed-logon and logon auditing, audit-policy changes, Security log clearing, process creation with command line, network connect events, registry persistence events, DNS queries, driver load events, WMI subscription changes.

The application must display this coverage explicitly. A healthy dashboard must not imply complete endpoint visibility.

## 4. Evidence handling

- Raw baseline evidence: `reports/initial/raw/` (git-ignored).
- Sanitized baseline summary: `reports/initial/audit-summary.json`.
- Command lines and service/task arguments are **not** written to audit reports in raw form. The application stores redacted command lines for observations, with secret-pattern masking.
- Times are stored internally in UTC and displayed in local time.

## 5. Next baseline steps

1. Run Sentinel Local, collect its first normalized snapshot, and review the generated `Initial / Unreviewed` baseline in the UI.
2. Approve only items that have been verified by path, signer, publisher and context. Do not bulk-approve.
3. Investigate the review candidates above without killing processes or deleting files.
4. Re-collect after any approved Windows instrumentation change. Keep the previous baseline version.
5. Treat any deviation from this baseline as a question requiring evidence, not as proof of compromise.
