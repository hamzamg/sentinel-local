# Approval: Task Scheduler Operational channel

**Approval phrase:** `APPROVE TASK SCHEDULER CHANNEL`
**Status:** the channel is now enabled and readable. On 2026-11-25 a read-only
live run stored 50 records and the app reported the source `Healthy`; no new
action is required on this host. The enable/rollback commands below remain the
approval record for other hosts or a future rollback.

The Settings → Coverage and approvals switch uses exactly the commands below in
an elevated session. The UI requires `APPROVE TASK SCHEDULER CHANNEL` to enable
and `ROLLBACK TASK SCHEDULER CHANNEL` to disable. The action was not executed
during the development/test session.

## Exact commands

Read-only baseline:

```powershell
wevtutil gl Microsoft-Windows-TaskScheduler/Operational
Get-WinEvent -ListLog 'Microsoft-Windows-TaskScheduler/Operational' |
  Format-List LogName,IsEnabled,RecordCount,MaximumSizeInBytes,LogMode
```

Enable (elevated):

```powershell
wevtutil sl Microsoft-Windows-TaskScheduler/Operational /e:true
```

Verify:

```powershell
wevtutil gl Microsoft-Windows-TaskScheduler/Operational
Get-WinEvent -ListLog 'Microsoft-Windows-TaskScheduler/Operational' |
  Format-List LogName,IsEnabled,RecordCount
```

Then open Sentinel Local → Health. The Task Scheduler source should become
healthy. The app's detection rules for task creation/change can now see events
instead of relying only on five-minute snapshots.

## Expected effect

- Task creation, update, deletion, start and action events are written locally.
- Log volume grows with scheduled-task activity; the default maximum size may
  wrap. Review the size before enabling.
- Snapshot collection remains active; events improve latency but do not replace
  the baseline inventory.

## Rollback

```powershell
wevtutil sl Microsoft-Windows-TaskScheduler/Operational /e:false
```

Verify `IsEnabled` is false again. Do not delete the channel.

## Stop conditions

- The channel is managed by policy and the local change is overridden.
- Event volume exceeds the agreed disk budget.
- The app reports parse errors or duplicate task facts at an unexpected rate.
