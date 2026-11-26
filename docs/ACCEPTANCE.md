# Acceptance — Definition of Done

**Status as of 2026-11-25.** Each item is marked pass, partial or not run. Partial
items state the environment limitation; they are not presented as complete.

## Functional

| Requirement | Status | Evidence / limitation |
|---|---|---|
| Builds and runs on Windows 11 x64 | Pass | Release binary built and launched; see quality gate |
| Shows real data-source health | Pass | Health page and SQLite source_health rows |
| Collects processes | Pass | 266–363 live processes, Windows API |
| Collects services | Pass | 309 services via fixed read-only adapter |
| Collects scheduled tasks | Pass | 14 non-Microsoft tasks |
| Collects startup entries | Pass | 10 deduplicated entries; `.lnk` targets resolved when Windows exposes them |
| Collects TCP/UDP endpoints | Pass | 130–305 endpoints via IP Helper |
| Collects drivers | Pass | 446 driver rows |
| Reads available Windows event logs | Pass | System/Application/Defender/PowerShell/WMI; Task Scheduler Operational ingested 50+ records; elevated run read Security (25,798 records) and stored 6,531 events |
| Reads Sysmon if already enabled | Pass | Elevated read-only run read 32,112 records and stored 100 new events; source marked `Healthy`. Standard-user access remains `Unauthorized` unless elevated or granted Event Log Readers |
| Reads Defender status without changing it | Pass | Defender cmdlets read-only |
| Stores events locally and avoids duplicates | Pass | Idempotent event_key; storage tests |
| Detects rules from synthetic fixtures | Pass | 12 scenario tests |
| Shows evidence and explanation per alert | Pass | Alert detail + evidence timeline |
| Shows Authenticode status and publisher | Pass | Services, tasks, startup, drivers; catalog fallback; live run showed publisher names |
| Resolves startup shortcuts | Pass | Fixed read-only WScript.Shell resolver; unresolved/missing targets remain Unknown |
| Notification opens the exact alert | Partial | Direct Windows toast is owner-verified as delivered; click handler, focus fallback and E2E event path pass. A live body click was not independently observed; Action Center behavior is not guaranteed |
| Settings page organization | Pass | Deep-linked tabs: General, Collection, Appearance, Detection rules, Coverage, Baseline, Data and Audit |
| About page | Pass | Tabs for app, privacy, terms and an administrator guide; each tab is a separate file |
| Privacy and terms text | Partial | Expanded 2026-11-25 with a prospective effective date of 2026-12-25; owner/legal review is still pending (`DEF-LEGAL-005`) |
| Sidebar collapse and navigation | Pass | Persisted collapse, custom tooltips, independently scrolling nav and fixed baseline footer |
| Rule TOML path and enable switch | Pass | Path shown per rule; switch edits only the local TOML copy and reloads |
| Page size selector | Pass | 10/20/30/50/100 on all paginated tables, reports, health and baseline lists |
| Restart as administrator | Partial | Native UAC relaunch uses a GUI-subsystem binary and `ShellExecuteExW` (`SEE_MASK_NOASYNC` + `SEE_MASK_NOCLOSEPROCESS`); in development the original window hides and stays alive until the elevated process exits, keeping the Vite dev server up; release exits immediately. Compile-tested; the assistant did not execute UAC |
| Approval coverage actions | Partial | Admin-only fixed commands with phrase confirmation, backup and audit log; not executed during this session |
| Live coverage status and history | Partial | Read-only elevated channel/audit status and append-only history are implemented; UAC execution still requires a disposable VM |
| Module size policy | Pass | Soft/hard limits documented and enforced; 246 files checked with 0 soft warnings, 0 hard failures |
| Release checksums | Pass | Read-only SHA-256 manifest helper, SBOM generator and docs/RELEASE.md |
| Development Authenticode signing | Pass | Self-signed certificate outside the repository; Tauri sign hook covers the patched app, plugins, uninstaller and installer; PFX/store inputs, RFC3161 timestamps and `-RequireTrusted` verification implemented |
| Report preview library | Pass | Lazy-loaded `react-markdown` + `remark-gfm`; raw HTML is not enabled |
| Restore UI | Pass | Backup list, exact-phrase confirmation, safety copy, SQLite online restore and process restart |
| Diagnostics bundle | Pass | Local JSON inventory of versions, sources, settings and recent action names |
| Generates daily and weekly reports | Pass | Markdown + JSON; manual and scheduled |
| Arabic/English, RTL/LTR, themes | Pass | UI verified in both directions |
| No fake production data | Pass | Empty states / real queries only |

## Safety

| Requirement | Status | Evidence |
|---|---|---|
| Does not change Defender/Firewall/UAC automatically | Pass | No automatic write cmdlets/APIs; only fixed, elevated audit/channel approvals are exposed |
| Does not install Sysmon/service/task without approval | Pass | No such code path |
| Does not kill/delete/quarantine | Pass | No response APIs; UI has no such buttons |
| No Internet telemetry | Pass | No HTTP client; CSP/remote-content denial |
| Tauri frontend has no broad permissions | Pass | `core:default` + narrow notification capability |
| All potentially changing actions documented | Pass | `SECURITY.md`, `docs/SECURITY-BOUNDARIES.md` |

## Quality

| Requirement | Status | Evidence |
|---|---|---|
| Rust tests pass | Pass | `cargo test --workspace` |
| Clippy with `-D warnings` | Pass | workspace/all-targets |
| Rust formatting | Pass | `cargo fmt --all --check` |
| Frontend typecheck/build | Pass | `bun run build` |
| Biome check | Pass | `bunx biome check .` |
| Frontend tests | Pass | 13 Vitest tests |
| Frontend E2E | Pass | 12 Playwright/Chrome tests: navigation, deep link, notification focus, settings tabs, keyboard tabs, report preview, data/restore UI, About/admin guide, sidebar collapse/tooltips, RTL switch, RTL, theme |
| No unhandled TypeScript errors | Pass | strict tsconfig |
| Coverage gaps visible | Pass | Health/Overview warnings |
| Documentation sufficient to install/run/remove | Pass | README, INSTALLATION, USER-GUIDE, TROUBLESHOOTING |
| Performance measurement documented | Pass | Release + soak measurements in `docs/PERFORMANCE.md` |
| Unsigned release status stated | Pass | README/SECURITY state no signature claim |
| NSIS installer | Pass | 4.00 MiB build; the sign hook signs the patched app, plugins, uninstaller and installer; install/uninstall verified cleanly in an isolated path |
| Dependencies installed from lockfile | Pass | `bun install --frozen-lockfile` and local Tauri CLI |

## Known partials and gaps

1. **Security log** — readable in the elevated verification (25,798 records, 6,531 stored) but not readable as a standard user; default unelevated runs still report `Unauthorized`.
2. **Sysmon** — elevated read-only verification ingested 100 new events (32,112 records in the channel) and marked the source `Healthy`; the standard-user run remains `Unauthorized`. No permanent ACL change was made.
3. **Notification click** — live toast delivery is owner-verified; the body-click focus/event handoff is E2E-tested. Action Center behavior is not guaranteed. The notification contains no command lines/secrets.
4. **Signature publisher** — the publisher is extracted for verified signers; a signer is not a proof of safety, and unsupported/catalog-less files remain `Unknown`.
5. **Shortcut targets** — resolved when Windows exposes the target; missing targets or COM policy failures remain `Unknown`.
6. **Soak test** — a short isolated soak is recorded; a multi-day retention/growth run is still required before deployment claims.
7. **Repository signing** — local builds use a self-signed development certificate and Windows reports an untrusted root. A SignPath Foundation OSS workflow is committed, but external acceptance and a trusted signed run are still pending (`DEF-SIGN-008`).
8. **Coverage action execution** — Task Scheduler/audit actions and restart-as-admin
    require an elevated UAC session and were not executed in this test run.

## Deferred register

Deferred work is tracked with stable IDs in `docs/DEFERRED.md`:

- `DEF-UAC-001` — elevated coverage acceptance matrix.
- `DEF-SOAK-003` — 24–72 hour soak.
- `DEF-LEGAL-005` — privacy/terms review refresh.
- `DEF-CI-007` — remote GitHub Actions run.
- `DEF-SIGN-008` — CA-issued signing and SmartScreen reputation.

## Explicit non-claims

- The endpoint is not declared clean or compromised.
- Snapshot coverage is not complete.
- The database is not encrypted or tamper-evident.
- The application is not an antivirus and does not replace Defender/Firewall.
- No Windows instrumentation was enabled by this repository or its test run to
  reach this status. Sysmon was activated outside this repository; its channel is
  still unreadable to the standard user, so it is not live telemetry in this app.
- The installer test created and removed its own HKCU uninstall key and Start
  Menu shortcut; it did not change Defender, Firewall, UAC, audit policy, services,
  drivers or scheduled tasks.
