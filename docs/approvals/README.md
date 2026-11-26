# Windows instrumentation approval package

**Status: not executed.** No command in this directory was run against Windows.
The application remains read-only. These files are decision records, not an
installer and not an automatic action.

Each proposal states the exact command, expected effect, verification and
rollback. Execution requires explicit approval for that specific file. A general
"continue" is not approval. Use the approval phrase shown in the file.

Current observed state (2026-11-25, read-only checks):

| Item | Observation |
|---|---|
| Sysmon optional feature | `Win32_OptionalFeature` reports `Sysmon` InstallState 1 |
| Sysmon service feature | `Sysmon-Service` reports InstallState 1 |
| `C:\Windows\System32\sysmon.exe` | present |
| Sysmon service | present, automatic, **Running** |
| Sysmon driver | `SysmonDrv` boot-start, **Running** |
| Sysmon Operational channel | elevated read verified (32,112 records); standard user still **Access is denied** |
| Security log | elevated read verified (25,798 records); standard user still `Access is denied` |
| Task Scheduler Operational | enabled and readable; live ingestion verified with 50 records |
| Advanced audit policy | not readable without elevation |

Sysmon was activated outside this repository. The app observes the running
service and an elevated read-only run verified live ingestion; the standard-user
run still reports `Unauthorized`. No configuration or permanent read permission
was changed. A future persistent deployment may still choose Event Log Readers,
but that is a separate owner decision.

## Order of work

1. [Sysmon](SYSMON.md) — configuration review and channel read access; service/driver already running.
2. [Security log access](SECURITY-LOG.md) — no audit-policy change; read access only.
3. [Task Scheduler channel](TASK-SCHEDULER.md) — small, reversible channel change.
4. [Read-only coverage verification](COVERAGE-VERIFY.md) — completed 2026-11-25 in an elevated session; no channel or ACL change.
5. [Advanced audit policy](AUDIT-POLICY.md) — broadest privacy and volume impact; do last.

## Rules for every proposal

- Export or record the current state before changing anything.
- Change one item at a time.
- Verify with the read-only command and with Sentinel Local's Health page.
- Roll back on unexpected volume, errors or privacy impact.
- Never disable Defender, Firewall, UAC, Secure Boot or tamper protection.
- No free-form command may run from the WebView or from a detection rule.
  Settings may request only the fixed allowlisted actions, in an elevated
  session, after the exact confirmation phrase.
- Audit changes write an `auditpol` backup before the change and a local
  audit-log entry after it.

The Settings page includes a “Coverage and approvals” card for these decisions.
The Task Scheduler and audit controls are disabled until the app is restarted as
administrator; Sysmon/Security channel access also requires that elevated
session. None of these controls was executed during development or testing.
