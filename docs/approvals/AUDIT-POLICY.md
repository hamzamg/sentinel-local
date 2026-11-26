# Approval: Advanced audit policy

**Approval phrases (per switch):**

| Switch | Enable | Roll back |
|---|---|---|
| Logon | `APPROVE AUDIT LOGON` | `ROLLBACK AUDIT LOGON` |
| Policy change | `APPROVE AUDIT POLICY CHANGE` | `ROLLBACK AUDIT POLICY CHANGE` |
| Sensitive privilege use | `APPROVE AUDIT PRIVILEGE USE` | `ROLLBACK AUDIT PRIVILEGE USE` |

**Status:** not executed. `auditpol /get` is not readable by the current
standard-user process. This is the broadest and highest-privacy-impact proposal.

Do not enable every subcategory. Start with the minimum needed by the shipped
rules and measure volume for at least 24 hours.

The Settings → Coverage and approvals switches use exactly these subcategory
commands in an elevated session, with the matching confirmation phrase and an
`auditpol` backup written to the application data folder first. They were not
executed during the development/test session. Process Creation and the
command-line registry value are not exposed by the app.

## Read-only baseline (elevated)

```powershell
auditpol /get /category:*
auditpol /backup /file:"$env:TEMP\sentinel-audit-before.csv"
Get-Item "$env:TEMP\sentinel-audit-before.csv" | Select-Object FullName,Length
```

Store the backup outside temporary cleanup and record its hash.

## Minimal proposed subcategories

These support the shipped detections and do not by themselves enable command
line capture.

```powershell
auditpol /set /subcategory:"Logon" /success:enable /failure:enable
auditpol /set /subcategory:"Audit Policy Change" /success:enable /failure:enable
auditpol /set /subcategory:"Sensitive Privilege Use" /success:enable
```

Optional, only after reviewing privacy and volume:

```powershell
auditpol /set /subcategory:"Process Creation" /success:enable
```

Command-line inclusion for 4688 is a separate registry change
(`ProcessCreationIncludeCmdLine_Enabled`). It is **not** part of this proposal.
Without it, process creation events lack command lines; with it, sensitive
arguments can enter the local log. Do not enable it without a separate approval.

## Verification

```powershell
auditpol /get /subcategory:"Logon"
auditpol /get /subcategory:"Audit Policy Change"
auditpol /get /subcategory:"Sensitive Privilege Use"
```

Then open Sentinel Local → Health and Timeline. Events must appear only when
Windows naturally generates them; do not create fake logons or audit changes to
test. The Security log must first be readable via the separate approval.

## Expected effect

- More Security events on disk, especially logon and policy-change events.
- Sensitive-privilege events can be high volume on busy hosts.
- Privacy scope expands to account names and security-relevant actions. The app
  redacts text before storage but does not encrypt the database.
- No Defender, Firewall, UAC or Secure Boot change.

## Rollback

Restore the saved policy:

```powershell
auditpol /restore /file:"$env:TEMP\sentinel-audit-before.csv"
```

Or disable each subcategory explicitly with the same `auditpol /set` command and
`:enable` replaced by `:disable`. Verify with `auditpol /get /category:*` and
record the result.

## Stop conditions

- The before/after backup cannot be read or hashed.
- Event volume exceeds the agreed disk budget within one hour.
- The policy is controlled by Group Policy and local changes are overwritten.
- Sensitive command lines or credentials appear in stored events.
