# Approval: Sysmon configuration review and channel access

**Approval phrase:** `APPROVE SYSMON VERIFY`
**Status:** verified read-only on 2026-11-25. The service and boot-start driver
are running; an elevated run read 32,112 records and stored 100 new events with a
`Healthy` source. A standard-user read still returns `Access is denied`. Do
**not** run `sysmon -i` again. No configuration or permanent ACL change was made.

This package replaces the earlier activation proposal. There is no installation
step here. The remaining decision is whether to inspect the running configuration
(read-only) and grant channel read access (elevation or a reader permission) so
Sentinel Local can ingest events.

## Preconditions

- Run an elevated PowerShell only in the interactive administrator session.
- Do not download or install a second Sysmon copy; the optional feature and
  `C:\Windows\System32\sysmon.exe` are already present.
- Record current service/driver/channel state before any change.
- No config file is shipped or installed by this repository.

## Read-only verification

```powershell
Get-Service Sysmon, SysmonDrv | Format-Table Name,Status,StartType
Get-CimInstance Win32_SystemDriver -Filter "Name='SysmonDrv'" |
  Format-List Name,State,StartMode,PathName
Get-WinEvent -ListLog 'Microsoft-Windows-Sysmon/Operational' -ErrorAction SilentlyContinue |
  Format-List LogName,IsEnabled,RecordCount,MaximumSizeInBytes
Get-WinEvent -LogName 'Microsoft-Windows-Sysmon/Operational' -MaxEvents 3 -ErrorAction SilentlyContinue |
  Select-Object TimeCreated,Id,ProviderName
```

Current result from the standard user: service/driver running, channel read
denied. The app reports the source as `Unauthorized`.

## Optional configuration inspection

This is read-only, but it requires elevation and is intentionally not executed by
the app:

```powershell
$sysmon = "$env:SystemRoot\System32\sysmon.exe"
& $sysmon -c
```

Review the output for event filters, hashing and excluded paths. Do not update
the configuration (`sysmon -c <file>`) without a separate approval that includes
the exact XML, schema check, impact and rollback.

## Channel read access options

**Option A — run Sentinel Local elevated for the session.** No persistent ACL
change. Verify Health → Sysmon becomes `Healthy` and events appear. Close the
elevated app after the investigation.

**Option B — use an event-log reader permission.** Test the narrowest available
reader group/ACL for the Sysmon channel in a lab or with a change record. Do not
change the channel ACL with an unreviewed SDDL. Roll back the exact membership or
ACL change if it does not work.

## Expected effect

- With read access, the app can normalize the configured Sysmon event IDs and
  evaluate them locally.
- Sysmon continues writing events; disk use and event volume are controlled by
  its existing configuration, not by this app.
- No cloud upload; the app still redacts before storage.

## Verification after access is granted

- App Health: Sysmon source moves from `Unauthorized` to `Healthy`.
- Timeline shows real Sysmon event IDs.
- No parse errors or unexpected event volume for at least 15 minutes.
- Compare the app's stored event count with the channel record count.

## Rollback / removal

Only if the owner decides to remove Sysmon itself (separate decision):

```powershell
$sysmon = "$env:SystemRoot\System32\sysmon.exe"
& $sysmon -u force
Get-Service Sysmon, SysmonDrv -ErrorAction SilentlyContinue
```

Channel read access rollback is the inverse of the chosen option: close the
elevated app, or remove the exact reader membership/ACL change.

## Stop conditions

- Any command would reinstall or reconfigure Sysmon without a new approval.
- The channel is already readable; do not change permissions.
- Event volume or privacy exposure exceeds the agreed budget.
