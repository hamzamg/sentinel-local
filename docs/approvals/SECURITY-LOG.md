# Approval: Security event log read access

**Approval phrase:** `APPROVE SECURITY LOG READ`
**Status:** read-only verification completed on 2026-11-25 in an elevated
session. The Security channel was readable (25,798 records; 6,531 stored) and the
source was `Healthy`. A standard-user process still receives `Access is denied`.
No audit policy or permanent group membership was changed.

This proposal grants **read access only**. It does not change audit policy and
does not enable new event categories. Events that Windows is already recording
can be read after access is granted; missing categories still require the
separate audit-policy decision.

The Sysmon Operational channel is a separate source. It is also currently
`Access is denied` to the standard user; do not assume Security-log access grants
Sysmon access. See `docs/approvals/SYSMON.md`.

## Option A — run the app elevated (temporary)

- Start Sentinel Local from an elevated terminal for the session.
- No group membership and no persistent permission change.
- Verification: Health → Security log becomes readable; the Security source is
  healthy; logon/audit events appear in Timeline.
- Rollback: close the elevated app and relaunch normally.
- Risk: the whole app runs with administrator rights. Keep read-only behavior
  and do not use this as the default deployment mode.

## Option B — Event Log Readers membership (persistent)

Run once in an elevated PowerShell. Replace the account if the app runs under a
different user.

```powershell
$account = "$env:USERDOMAIN\$env:USERNAME"
Add-LocalGroupMember -Group "Event Log Readers" -Member $account
```

Verify:

```powershell
whoami /groups | Select-String "Event Log Readers"
Get-WinEvent -LogName Security -MaxEvents 1 |
  Select-Object TimeCreated,Id,ProviderName
```

Sign out and back in if the group token is not present in the current session.
Then open Sentinel Local → Health. The Security source must become `healthy`.

Rollback:

```powershell
$account = "$env:USERDOMAIN\$env:USERNAME"
Remove-LocalGroupMember -Group "Event Log Readers" -Member $account
```

## Expected effect

- The app can read existing Security events: logon/logoff, audit policy changes,
  security log clear, privilege use, and other categories Windows already audits.
- No new events are generated; event volume and privacy impact do not change.
- The app's redaction still applies before storage, but raw Security events may
  contain account names and command lines if those categories are audited.

## Stop conditions

- The account is a domain account and local group membership is not the right
  control; use the domain equivalent and document it.
- The app is deployed as a service under a different identity.
- Security events contain sensitive data outside the agreed retention scope.
