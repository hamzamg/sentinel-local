# Installation

## 1. Supported host

- Windows 11 x64 (verified on build 26300).
- A standard user account. Administrator is **not** required to run Sentinel Local.
- WebView2 Runtime (present on the verified host; also installed by current Windows).
- ~250 MB free disk for a build; runtime data depends on retention and event volume.

## 2. Build prerequisites

| Tool | Verified version | Purpose |
|---|---|---|
| Rust stable | 1.100.0 | Backend and Tauri |
| MSVC C++ Build Tools | Visual Studio Build Tools 18 | Linker and Windows SDK |
| Bun | 1.4.4 | Frontend install/build |
| Tauri CLI | 2.12.6 | Local `@tauri-apps/cli` via `bun run tauri` |
| WebView2 | 158.0.4370.33 | Tauri WebView |

Check:

```powershell
rustc --version
cargo --version
bun --version
bun run tauri --version
```

If MSVC is missing, install the "Desktop development with C++" workload. Do not
install it silently with administrator rights without the user's approval.

## 3. Development run

```powershell
cd apps/desktop
bun install
bun run tauri dev
```

`bun run tauri dev` starts Vite on `127.0.0.1:1420` and the Tauri window.
Opening `http://localhost:1420` in a normal browser will not have Tauri IPC and
will show the startup error screen; use the Tauri window.

If you run the debug executable directly without Vite, the window shows
"localhost refused to connect". Use `bun run tauri dev`, or build the bundled
frontend first.

## 4. Production build

```powershell
cd apps/desktop
bun run build
bun run tauri build
```

The NSIS installer is created under
`<cargo-target>/release/bundle/nsis/` (on this host:
`%USERPROFILE%\.cargo\shared-target\release\bundle\nsis\Sentinel Local_0.1.0_x64-setup.exe`).
The installer is per-user and does not create a Windows service.

Verified install/uninstall test (2026-11-24):

- silent install to an isolated `%TEMP%\sentinel-install-test` path;
- installed `sentinel-desktop.exe` and `uninstall.exe`;
- HKCU uninstall key `Sentinel Local` and Start Menu shortcut created;
- installed app launched and was stopped;
- silent uninstall removed the directory, shortcut and HKCU key.

Release binaries are unsigned unless a trusted code-signing certificate is
configured. The documentation must not claim a signature that does not exist.

## 5. First run

1. The app creates `%LOCALAPPDATA%\local.sentinel.monitor\`. For isolated tests,
   an absolute `SENTINEL_DATA_DIR` environment variable overrides this path; the
   normal installed app does not set it.
2. It copies the 12 default TOML rules into `...\rules\` (existing files are not overwritten).
3. It creates the SQLite database, reads the available snapshots/logs, and creates
   the **Initial / Unreviewed** baseline.
4. It generates an initial daily/weekly report. Today's daily report is refreshed
   while the app runs.
5. Review the baseline and the initial audit documentation before trusting items.

## 6. Data and uninstallation

Application data is **not** automatically removed by uninstalling the app. To
remove all local data:

```powershell
# Close Sentinel Local first.
Remove-Item -LiteralPath "$env:LOCALAPPDATA\local.sentinel.monitor" -Recurse -Force
```

This deletes the database, reports, exports, backups, logs and local rule copies.
It does not change Windows settings or any other application.

## 7. Optional instrumentation (not included)

Sysmon service activation, audit subcategories, Security log access and
event-log sizing are **not** installed or enabled by this build. If coverage
needs to increase, use the separate approval package in `docs/approvals/`.
Each change includes the exact command/config, impact, verification and
rollback, and must be approved explicitly.

The Windows optional feature and `C:\Windows\System32\sysmon.exe` are present;
the Sysmon service and driver are running. The Operational channel is not
readable to the standard user, so the app reports `Unauthorized`, not `Healthy`.
Do not install a second Sysmon copy from Sysinternals. Channel read access needs
a separate approval.

Settings → Coverage and approvals can request an elevated restart. In an
elevated session it exposes fixed, confirmation-gated controls for the Task
Scheduler channel and selected audit subcategories. No coverage action was
executed during the build/test session; read `docs/approvals/` before using them.
