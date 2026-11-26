# Troubleshooting

## The window is blank or says "localhost refused to connect"

You are running a debug Tauri binary without the Vite dev server. Use:

```powershell
cd apps/desktop
bun run tauri dev
```

For a standalone window, run `bun run build` and then `bun run tauri build`, or
run the packaged release build. Opening `http://localhost:1420` in a browser is
not the application (no Tauri IPC) and will show the startup error.

## `bun run tauri` says "command not found: tauri"

Run `bun install` in `apps/desktop`. The local `@tauri-apps/cli` is a
devDependency and provides the `tauri` binary used by the package script. If the
install is intentionally skipped, use the global `cargo tauri` command with the
same arguments. Do not install a second global CLI just to work around a missing
local install.

## "The Tauri backend is unavailable"

The UI is running outside the Tauri shell. Start it through `bun run tauri dev`
or the installed desktop app.

## `Chrome_WidgetWin_0` unregister error in `tauri dev`

```
Failed to unregister class Chrome_WidgetWin_0. Error = 1412
```

This is WebView2/Chromium teardown noise when the dev process closes while a
WebView2 window still exists. Error 1412 is `ERROR_CLASS_HAS_WINDOWS`. It is not
an application error, does not affect the database or release build, and needs no
action. If the dev process remains stuck, close the window and rerun
`bun run tauri dev`.

## A terminal window appears after "Restart as administrator"

Sentinel Local is built as a GUI-subsystem binary in both debug and release, so
the elevated instance does not create or inherit a console. The terminal running
`bun run tauri dev` is your shell/launcher and remains open; close it after the
app starts if you do not need it. During the development elevated handoff the
original app is kept hidden until the elevated instance exits, which also keeps
the Vite dev server alive so `http://localhost:1420` does not disappear. Release
builds exit immediately after the handoff and use their embedded assets. UAC
itself still appears; Sentinel Local never bypasses or suppresses the consent
prompt.

## Security log shows Unauthorized

Expected in a standard-user context. Sentinel Local does not elevate itself or
change audit policy. Options:

- Run the application as an administrator (explicit user decision), or
- Add the user to **Event Log Readers** (a Windows group change, requires approval),

then restart. Coverage without this source is shown as partial; the app continues.

## Sysmon shows Unauthorized

Sentinel Local never installs or configures Sysmon. On the audited host the
Sysmon service and driver are now running, but the Operational channel is not
readable to the standard user, so the app correctly reports `Unauthorized`.
Grant channel read access (elevation or the appropriate event-log readers
permission) only with explicit approval; do not install a second Sysmon copy.
Use `docs/approvals/SYSMON.md` and `docs/approvals/SECURITY-LOG.md`.

## Task Scheduler Operational is Disabled or Unreadable

On this host the channel is enabled and readable, and a live run verified 50
records. On another host, Sentinel Local reports `Disabled` or `Unauthorized` and
falls back to periodic scheduled-task snapshots. Enabling the channel or granting
read access is a Windows change and is not executed automatically. See
`docs/approvals/TASK-SCHEDULER.md` for the exact command, verification and
rollback.

## A collector shows Error / Degraded

Open **Data sources & health** and read the last error and coverage note. Common
causes:

- PowerShell blocked by organizational policy → fixed read-only adapter fails.
- Access denied → Unauthorized; expected for Security log/optional features.
- Timeout → increase the relevant interval or check system load.
- SQLite busy → close a second instance or wait; the app uses WAL and a 5s busy timeout.

The UI remains responsive; a failed source does not stop the others.

## Database integrity check fails or the app cannot open the database

1. Close the app.
2. Back up `sentinel.db` and its `-wal`/`-shm` files if present.
3. Inspect the log at `%LOCALAPPDATA%\local.sentinel.monitor\logs\`.
4. Restore a verified backup (see `BACKUP-RESTORE.md`) or move the database aside
   to start a fresh one. Do not delete the old file until it is preserved.
5. Restart and verify `PRAGMA integrity_check` in Data Sources & Health.

## No notifications

- Windows Focus Assist/Do Not Disturb may suppress them.
- Settings → notifications must be enabled and the alert severity at/above the threshold.
- Duplicate alerts are deduplicated and do not re-notify within the window.
- Notification text intentionally contains no paths, command lines or secrets.
- Use Settings → Coverage → **Send test notification** and confirm the toast; the
  direct fallback uses the PowerShell AUMID in development builds.

## Reports are missing

- Confirm Settings → "Generate daily and weekly reports" is on.
- Use Reports → Generate daily/weekly for the current period.
- Check `%LOCALAPPDATA%\local.sentinel.monitor\reports\`.
- Today's daily report is refreshed by the scheduler while the app runs; a
  previous day's report is not rewritten.

## Backup fails

- Destination exists (the app avoids overwriting): try again or use the generated name.
- Disk full or permissions denied: free space/check the app data ACL.
- Close any tool holding an exclusive SQLite lock; then retry.

## Arabic text looks mixed with English

Rule names/descriptions and event evidence are English technical content; the UI
chrome is translated. Mixed-direction paragraphs use `dir="auto"` where possible.
If a path or command line looks reversed, it is displayed as LTR code.

## Application exited with code 101

This is usually a Rust panic. Check the daily log under
`%LOCALAPPDATA%\local.sentinel.monitor\logs\`; the application is a GUI-subsystem
binary, so runtime panics are not printed to the launcher terminal. A common
early-development cause was starting the collector outside the Tokio runtime;
the current build starts it inside `tauri::async_runtime`. Report the full panic
with version/commit and reproduction steps using synthetic data.
