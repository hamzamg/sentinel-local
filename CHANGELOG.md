# Changelog

All notable changes to Sentinel Local are documented here.

## [0.1.0] — 2026-11-24

### Added

- Rust workspace migrated from edition 2021 to edition 2024.
- Local Tauri CLI installation so `bun run tauri dev` works after `bun install`.
- Read-only Windows environment and security audit scripts.
- Sanitized audit summary and initial `Initial / Unreviewed` baseline documentation.
- Tauri 2 + React + TypeScript desktop application with 14 pages.
- Rust collectors for processes, TCP/UDP endpoints, services, scheduled tasks, startup entries, drivers, Defender status, firewall profiles and readable event logs.
- Sysmon detection and XML parsing without installation/configuration.
- SQLite WAL storage with numbered migrations, idempotent events, checkpoints and retention.
- Declarative TOML rule engine with 12 initial rules, confidence, score contributions, correlation windows and rate limiting.
- Alert deduplication, evidence timelines, status lifecycle, analyst notes and previewed evidence export.
- Baseline review and per-item trust approvals with reasons and expiry.
- Local Markdown/JSON daily and weekly reports.
- Arabic/English UI with RTL, light/dark/system themes, keyboard navigation and empty/error/loading states.
- Authenticode status and publisher extraction for services, tasks, startup entries and drivers, with a catalog-signature fallback and bounded cache.
- Native read-only Windows Firewall policy collection through `INetFwPolicy2`, with the PowerShell adapter retained as fallback only.
- Startup `.lnk` target resolution through the read-only Windows Shell API.
- Notification click handoff that opens the exact alert by id after window focus.
- Playwright E2E smoke suite for navigation, deep links, notification focus, RTL and themes.
- NSIS installer build and isolated per-user install/uninstall verification.
- Isolated soak harness (`scripts/validation/Invoke-SoakTest.ps1`).
- Separate Windows instrumentation approval package under `docs/approvals/`.
- Reorganized Settings into deep-linked tabs with rule TOML paths and direct enable switches, coverage approval controls, page-size selectors, and a native restart-as-administrator action.
- Added an About page with app information, privacy policy, terms of service and an administrator guide for Security/Sysmon access, Task Scheduler and audit policy.
- Added a collapsible sidebar with direction-aware custom nav tooltips and independent scrolling that keeps the baseline footer visible.
- Fixed switch direction in Arabic RTL and added a regression E2E test.
- Registered a Tauri notification `on_action` tap handler that focuses the window and opens the exact alert while the toast is on screen; window focus remains the fallback.
- Added read-only live coverage status and append-only coverage history with before/after state, audit-policy backup paths and SHA-256 hashes.
- Added a test-notification action and notification-click logging for repeatable Windows toast verification.
- Split large Rust and TypeScript modules into focused files and added a documented soft/hard file-size policy enforced by the quality gate and CI.
- Added translation parity tests, keyboard tab navigation, settings range validation, pagination clamping and a release checksum/signing checklist.
- Added a lazy-loaded Markdown report preview with GFM tables and safe raw-HTML handling.
- Fixed the dark-theme startup flash by applying the stored theme before first paint.
- Added a visible Windows toast fallback, test-notification logging and a notification diagnostics hint.
- Added backup listing and exact-phrase restore with a safety copy, SQLite online restore and application restart.
- Added a diagnostics bundle export containing versions, source states, settings and recent action names.
- Generated a local self-signed development code-signing certificate outside the repository, plus SBOM and signing scripts.
- Installed and ran `cargo audit` locally; documented deferred items with stable IDs.
- Admin-only fixed coverage actions for the Task Scheduler channel and selected audit subcategories, with exact-phrase confirmation, audit-policy backup and local audit logging.
- Rust unit/integration tests, synthetic detection scenarios, frontend tests and E2E tests.
- Built debug and release as GUI-subsystem binaries so the elevated instance cannot create a console, and relaunched through `ShellExecuteExW` without inheriting one.
- Kept the original window hidden during the elevated handoff and waited for the elevated process, so `tauri dev` keeps its Vite server alive and the elevated app no longer opens `localhost:1420` after the server stopped.
- Split all remaining soft-limit Rust, TypeScript, CSS and E2E files; the size policy now reports 0 soft warnings.
- Hardened release signing for PFX or certificate-store identities, RFC3161 timestamps, signature/hash verification and a fail-closed `-RequireTrusted` mode.
- Verified Windows toast delivery with the test-notification action; retained the E2E-tested click/focus handoff.
- Documented the harmless WebView2 `Chrome_WidgetWin_0` teardown message.
- Added a read-only coverage access probe; verified live Task Scheduler ingestion, then elevated read-only Sysmon (100 new events) and Security (6,531 events) ingestion, with both sources `Healthy`.
- Expanded the privacy policy and terms of use, added a root TERMS.md, and set a prospective effective date of 2026-12-25 pending owner/legal review.
- Added a manual SignPath Foundation workflow and open-source signing guide; the local self-signed certificate remains development-only.
- Documentation for architecture, threat model, data flow, boundaries, sources, installation, operation, troubleshooting, performance and backup/restore.

### Known limitations

- Sysmon service/driver are running and elevated read-only ingestion is verified; the standard-user run remains `Unauthorized` unless the app is elevated or the account is granted Event Log Readers.
- Security log is readable when elevated (verified) but reported `Unauthorized` in the default standard-user run; BitLocker and SMBv1 state still need elevation.
- Task Scheduler Operational is enabled and readable on this host; task snapshots remain active as a fallback.
- Short-lived processes/connections can be missed between snapshots.
- No packet capture, TLS inspection, memory scanning or kernel rootkit detection.
- The database is not encrypted and the application is not a tamper-evident evidence vault.
- Release binaries use a self-signed development certificate in this workspace; public trust and SmartScreen reputation require a CA-issued identity.
- No automatic update; no scheduled-task/service persistence.
- The self-signed installer/binary are untrusted by Windows; notification delivery is verified, while live click behavior should be confirmed per deployment.
- Long-duration soak and multi-day retention growth require separate testing.
