# Sentinel Local

**Local, read-only-by-default Windows security monitoring and evidence explanation.**

Sentinel Local is a Tauri 2 desktop application for one Windows 11 endpoint. Rust collects process, network, service, startup, scheduled-task and driver snapshots plus readable Windows event logs and Defender status. React presents the evidence, explainable alerts and local reports. It is designed to sit **alongside** Microsoft Defender and Windows Firewall, not to replace them.

> **Safety first.** The application never kills processes, deletes files, changes Defender or firewall policy, installs Sysmon, or creates a scheduled task/service/startup entry on its own. It runs as a standard user and makes no network connections. The optional Settings approval flow can, only after an elevated restart and an exact confirmation phrase, enable the Task Scheduler Operational channel or selected audit subcategories; every such action is fixed, backed up where applicable and written to the local audit log. It cannot guarantee that an endpoint is clean or compromised.

## Current status

- Read-only Windows audit package and initial baseline: **complete**.
- Tauri 2 + React + TypeScript + Tailwind desktop application: **working**.
- Rust collectors, SQLite/WAL storage, TOML rule engine, alerts, baseline review, timelines, daily/weekly reports, Arabic/English RTL UI: **implemented**.
- Automated Rust tests, frontend tests, E2E smoke tests, Clippy and Biome checks: **passing**.
- NSIS installer **built**, and per-user install/uninstall verified cleanly in an isolated path.
- Authenticode status and publisher name are collected for services, tasks, startup entries, drivers and selected processes; catalog-signed Windows binaries are checked through a fixed read-only PowerShell fallback.
- `.lnk` startup targets are resolved locally when Windows exposes them. The Tauri notification plugin reports a toast body click while the toast is visible, focuses the main window and opens the exact alert; window focus remains a fallback (live toast click still needs a manual observation).
- Task Scheduler Operational is now enabled and readable by the standard user;
  a live run stored 50 Task Scheduler records and marked the source `Healthy`.
- Sysmon service and driver are observed **Running**. An elevated read-only run
  read 32,112 Sysmon records, stored 100 new events and marked the source
  `Healthy`; the standard-user run still reports `Unauthorized`. Security was
  also readable in that elevated run (25,798 records, 6,531 stored). No permanent
  ACL or audit-policy change was made. See `docs/approvals/`.

See `docs/ACCEPTANCE.md` for the exact Definition-of-Done status and current limitations.

## What it does

- Collects process, TCP/UDP, service, startup, scheduled-task and driver snapshots.
- Reads System, Application, Defender, PowerShell, WMI and (when permitted) Security event logs.
- Detects Sysmon if it is already installed; never installs or configures it.
  When the channel is unreadable, it reports `Unauthorized` rather than claiming
  event coverage.
- Stores normalized evidence locally with SQLite WAL, first/last seen and checkpoints.
- Evaluates 12 declarative TOML rules with confidence, score contributions, correlation windows and false-positive notes.
- Creates deduplicated alerts with evidence timelines and investigation steps.
- Maintains an **Initial / Unreviewed** baseline; approval is per item with a required reason.
- Generates local Markdown + JSON daily/weekly reports.
- Resolves startup shortcuts and shows signer context without treating a signature as proof of safety.
- Supports Arabic/English, RTL/LTR, light/dark/system themes and accessible keyboard navigation.
- Routes a notification click to the exact alert through the notification plugin
  action handler and a pending-alert handoff on window focus.
- Settings is split into deep-linked tabs for general, collection, appearance,
  detection rules, coverage, baseline, data and audit views.
- The sidebar can collapse to icons with custom tooltips; its navigation scrolls
  independently while the baseline footer stays visible.
- An About page provides app information, a privacy policy, terms and an admin
  guide for every elevation-required capability.
- Settings provides a rule file path and switch per TOML rule, page sizes
  10/20/30/50/100 for tables, a native “Restart as administrator” action, and
  admin-only coverage approvals for Task Scheduler and audit policy.
- Fixed coverage actions require the exact confirmation phrase and are recorded
  in the local audit log; audit changes first write an `auditpol` backup.
- Coverage status is read live in an elevated session where possible; every change
  is appended to local history with before/after state and backup hashes.
- A test-notification action and structured logging make Windows toast click
  verification repeatable without changing Windows security settings.
- Reports preview uses a lazy-loaded, safe Markdown renderer with GFM tables.
- Settings → Data & backup lists local backups, supports exact-phrase restore
  with a safety copy and restart, and exports a redacted diagnostics bundle.
- The startup theme is applied before the first paint, avoiding a white flash on
  dark-theme launch.

## What it does not do

- No antivirus engine, quarantine, rollback or response actions.
- No packet capture, TLS inspection, payload collection, memory reading or keylogging.
- No cloud service, external IP reputation, GeoIP, LLM or telemetry upload.
- No Sysmon installation, Defender changes, firewall changes or privileged service.
- No automatic audit/channel changes. The only audit/channel changes are the
  explicit, fixed Settings approval actions described above.
- No claim of complete compromise detection.

## Architecture at a glance

```text
Windows APIs / Event Log / fixed PowerShell adapters
        │ read-only
Rust collectors → normalizer → redaction → SQLite/WAL
        │                         │
        │                         ├→ declarative rules → alerts/evidence
        │                         ├→ UI via allowlisted Tauri commands
        │                         └→ local Markdown/JSON reports
React WebView (untrusted presentation layer)
```

More detail: `docs/ARCHITECTURE.md`, `docs/THREAT-MODEL.md`, `docs/DATA-FLOW.md`, `docs/SECURITY-BOUNDARIES.md`.

## Quick start (development)

**Prerequisites (verified on this host):** Windows 11 x64, Rust stable 1.100, MSVC Build Tools, Bun 1.4, WebView2 Runtime, Tauri CLI 2.12.

```powershell
# from the repository root
cd apps/desktop
bun install                # installs the local Tauri CLI and Lefthook Git hooks
bun run tauri dev          # starts Vite + the Tauri window
```

`bun install` installs the local Git hooks. `pre-commit` formats staged
TypeScript/Rust files and enforces the file-size policy, `commit-msg` validates
Conventional Commits, and `pre-push` runs Biome, TypeScript, Vitest, rustfmt,
Clippy and the Rust workspace tests. See `docs/GIT-HOOKS.md` for details and
manual commands.

Do not open `http://localhost:1420` in a normal browser for the application experience: the Tauri IPC bridge is not present there. Use `bun run tauri dev`.

### Build

```powershell
cd apps/desktop
bun run build
bun run tauri build        # NSIS bundle; Windows build tools required
```

For the signed release path with a final signature verification, checksums and
SBOM, run `powershell -File ../../scripts/validation/Invoke-ReleaseBuild.ps1`
from `apps/desktop`. Public open-source releases use the SignPath Foundation
workflow in `docs/SIGNING-OSS.md`.

The verified installer is
`%USERPROFILE%\.cargo\shared-target\release\bundle\nsis\Sentinel Local_0.1.0_x64-setup.exe`.
It is per-user and creates no Windows service. During `tauri build`, the sign hook
signs the patched application binary, NSIS plugins, generated uninstaller and the
final installer with the local self-signed development certificate. Windows
reports an untrusted root until a CA-issued identity is used. The install/uninstall
test used an isolated `%TEMP%` directory and removed the installed files, Start
Menu shortcut and HKCU uninstall key.

### Quality gate

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd apps/desktop
bunx biome check .
bun run test
bun run test:e2e
bun run build
```

A convenience script is in `scripts/validation/Invoke-QualityGate.ps1`
(add `-RunAudit` for `bun audit`). The soak harness is
`scripts/validation/Invoke-SoakTest.ps1`.

## Local data

| Data | Location |
|---|---|
| Application data | `%LOCALAPPDATA%\local.sentinel.monitor\` |
| SQLite database | `%LOCALAPPDATA%\local.sentinel.monitor\sentinel.db` |
| Reports | `...\reports\daily\`, `...\reports\weekly\` |
| Evidence exports | `...\exports\` |
| Backups | `...\backups\` |
| Logs | `...\logs\` |
| Editable rule copies | `...\rules\` |

The database is not encrypted. Protect it with the OS account and full-disk encryption where appropriate. See `PRIVACY.md`, `TERMS.md` and `docs/BACKUP-RESTORE.md`.

For isolated tests only, set an absolute `SENTINEL_DATA_DIR` before starting the
app. This is read from the process environment, never from the WebView, and is
used by `scripts/validation/Invoke-SoakTest.ps1`. Do not point it at a directory
shared with another application.

## Initial audit snapshot (2026-11-24)

- Windows 11 Pro build 26300 x64, Secure Boot enabled, UAC enabled, RDP disabled.
- Defender Normal mode, real-time/behavior/tamper protection enabled, signatures current.
- Firewall Domain/Private/Public enabled.
- **Task Scheduler Operational is enabled and readable**; a live run ingested 50
  records and reported the source `Healthy`. An **elevated read-only run** read
  Sysmon (32,112 records, 100 new stored) and Security (25,798 records, 6,531
  stored), both `Healthy`. Standard-user Sysmon/Security remain `Unauthorized`
  unless the app is elevated or the account is granted Event Log Readers. The
  app did not install, configure or permanently re-permission any channel.
- Historical PUA detections are recorded; no active threat was established.

Read the evidence-first reports: `docs/audit/ENVIRONMENT-AUDIT.md`, `docs/audit/SECURITY-BASELINE.md`, `docs/audit/TOOLS-STATUS.md`.

The separate approval package is `docs/approvals/README.md` for Sysmon, Security
log read access, the Task Scheduler channel and advanced audit policy. Nothing in
that package was executed.

## Repository layout

```text
apps/desktop/          React + TypeScript UI and Tauri 2 shell
crates/                Rust workspace (core, Windows, event log, Sysmon, normalizer,
                       storage, rules, baseline, alerts, reports, collector)
config/detection-rules/12 declarative TOML rules
scripts/audit/         Read-only PowerShell audit package
docs/                  Architecture, security, user and operations documentation
reports/initial/       Sanitized audit summary (raw local evidence is git-ignored)
tests/                 Test guidance (Rust tests live with their crates)
```

## License

MIT. See `LICENSE`.
