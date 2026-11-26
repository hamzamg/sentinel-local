# Approval: read-only Sysmon and Security coverage verification

**Approval phrase:** `APPROVE COVERAGE VERIFY`
**Status:** completed by the owner on 2026-11-25 in an interactive elevated
session. The elevated probe read Sysmon (32,112 records), Security (25,798
records) and Task Scheduler (1,316 records); the app stored 100 new Sysmon events
and 6,531 Security events and marked both sources `Healthy`. No channel, ACL or
audit policy was changed.

This package changes no channel, ACL or audit policy. It only reads the existing
Sysmon and Security channels from an elevated session and records the result.

## Current evidence

- Task Scheduler Operational: enabled, readable and `Healthy`; a 40-second run
  stored 50 records.
- Sysmon: service and driver running; channel enabled; standard-user read denied.
- Security: channel enabled; standard-user read denied.
- Event Log Readers: the current user is not a member.
- Audit policy: not readable without elevation.

## Option A — session-only (recommended)

No persistent Windows change:

1. Save your work and close Sentinel Local.
2. Start Sentinel Local as administrator:
   - use **Settings → Coverage → Restart as administrator**, or
   - right-click the executable and choose **Run as administrator**.
3. Accept the UAC prompt. UAC itself is never bypassed.
4. Open **Data sources & health** and wait up to 30 seconds.
5. Confirm Sysmon and Security move from `Unauthorized` to `Healthy` and that
   their last-success timestamps are present.
6. Run the read-only probe from the elevated app session:

   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass `
     -File scripts/validation/Test-CoverageAccess.ps1 `
     -Output reports/validation/coverage-access-elevated.json
   ```

7. Export diagnostics, close the elevated app and return to the standard-user
   session.

This option grants no lasting access and is enough to verify parser, checkpoint
and health behavior.

## Option B — persistent read access (only if required)

Adding the account to **Event Log Readers** grants read access to event logs. It
is a local security-group change and is broader than this application:

```powershell
# Elevated PowerShell. Record current membership first.
Get-LocalGroupMember -Group "Event Log Readers"

Add-LocalGroupMember -Group "Event Log Readers" -Member "$env:USERDOMAIN\$env:USERNAME"
```

Sign out and sign in again so the new group token is applied, then run the app
and verify the two sources. Roll back with:

```powershell
Remove-LocalGroupMember -Group "Event Log Readers" -Member "$env:USERDOMAIN\$env:USERNAME"
```

Do not use this option on a shared or production host without a change record.
Prefer Option A unless the app must run unelevated permanently.

## Verification checklist

- [ ] Sysmon source is `Healthy` with a recent last-success timestamp.
- [ ] Security source is `Healthy` with a recent last-success timestamp.
- [ ] Timeline shows at least one real Sysmon event and one Security event.
- [ ] No parse-error or checkpoint-gap spike for 15 minutes.
- [ ] The elevated probe JSON is preserved outside the repository or summarized
      in the validation report.
- [ ] The session is closed, or the group membership is rolled back.

## Stop conditions

- UAC is cancelled or the app remains unelevated.
- A channel is disabled or managed by policy.
- Event volume exceeds the agreed budget.
- The app reports repeated parse errors or duplicate facts.

## Rollback

Option A has no persistent state to roll back. Option B uses the
`Remove-LocalGroupMember` command above. This repository never changes audit
policy, Defender, Firewall or Sysmon configuration as part of this verification.
