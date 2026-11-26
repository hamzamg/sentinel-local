# Quality Gate — 2026-11-25

Commands and results from the repository root and `apps/desktop`. All checks are
local and read-only with respect to Windows; the release build creates artifacts
inside the Cargo/build directories only.

| Gate | Command | Result |
|---|---|---|
| Rust formatting | `cargo fmt --all --check` | **PASS** |
| Rust lint | `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** |
| Rust tests | `cargo test --workspace` | **PASS — 72+ tests** |
| Dependency install | `bun install --frozen-lockfile` | **PASS** |
| Frontend lint/format | `bunx biome check .` | **PASS** |
| Frontend tests | `bun run test` | **PASS — 13 tests** |
| Frontend E2E | `bun run test:e2e` | **PASS — 12 tests** (Playwright + installed Chrome) |
| Frontend build | `bun run build` | **PASS** |
| Release app binary | `bunx tauri build --no-bundle` | **PASS** — `sentinel-desktop.exe` |
| NSIS installer | `bun run tauri build` | **PASS** — 4.00 MiB setup; the sign hook signed the patched app, NSIS plugins, uninstaller and installer |
| Install/uninstall | silent install + uninstall in `%TEMP%` | **PASS** — installed EXE reports the development signer and RFC3161 timestamp (untrusted root); files, shortcut and HKCU key removed cleanly |
| Authenticode (development) | `Invoke-ReleaseSign.ps1` | **PASS** — PFX/store identity, RFC3161 timestamp, verified signer and hash; untrusted root expected for the dev certificate |
| Isolated soak | `Invoke-SoakTest.ps1 -Minutes 15 -HideWindow` | **PASS** — 905 s, 0 alerts, flat 41.59 MB working set, DB 1.27→3.00 MB, WAL 0 after clean close |
| File size policy | `bun scripts/validation/check-file-sizes.mjs` | **PASS** — 247 files, 0 soft warnings, 0 hard failures, 0 exceptions |
| Local Git hooks | `bunx lefthook validate` + full `pre-push` | **PASS** — Lefthook 2.2.3; staged TS/Rust formatting, commit-msg rejection and all hook groups verified |
| GUI subsystem | PE header check | **PASS** — debug and release both subsystem 2 (GUI); no elevated console window |
| Elevated dev handoff | source review + `cargo check` | **PASS (compile-only)** — hidden parent waits for the elevated process, keeping the Vite server alive |
| Report preview | lazy `react-markdown` + `remark-gfm` | **PASS** — rendered Markdown, GFM tables and safe raw-HTML handling |
| Restore UI | Settings → Data & backup | **PASS** — backup list, exact-phrase confirmation, safety copy, SQLite online restore and restart |
| Diagnostics bundle | Settings → Data & backup | **PASS** — version/source/settings/action inventory, no command lines or secrets |
| Coverage access probe | `Test-CoverageAccess.ps1` | **PASS** — elevated: Sysmon, Security and Task Scheduler readable; standard user still denied for Sysmon/Security |
| Bun dependency audit | `bun audit --json` | **PASS** — `{}` after Vitest 4.1.12 |
| Cargo dependency audit | `cargo audit` | **PASS with warnings** — 0 vulnerabilities; 6 unmaintained/unsound advisories, mostly Linux-only transitive crates |

Machine-readable gate report: `reports/validation/quality-gate.json` (local,
git-ignored).

## Local Git hooks

`lefthook.yml` runs staged Biome/rustfmt and the file-size policy on
`pre-commit`, validates Conventional Commits on `commit-msg`, and runs Biome,
`tsc --noEmit`, Vitest, rustfmt, Clippy and `cargo test --workspace` on
`pre-push`. The hooks are documented in `docs/GIT-HOOKS.md`; CI and
`Invoke-QualityGate.ps1` remain the authoritative gates.

## Unsafe code gate

FFI hardening follows `docs/UNSAFE-POLICY.md`; the current inventory is in
`docs/UNSAFE-AUDIT.md`. `cargo clippy --workspace --all-targets -- -D warnings`
also enforces `unsafe_op_in_unsafe_fn` and documented unsafe blocks. Safe crates
use `#![forbid(unsafe_code)]`.

## Test coverage summary

`cargo test --workspace` reports **72+ tests** across:

- Core redaction, path handling, risk and utility helpers.
- Storage migrations, idempotency, baseline diff, network sessions, alerts,
  settings, retention, backup and append-only coverage history.
- Rule loading, toml_edit enable toggles and the 12 synthetic detection scenarios.
- Event-log XML extraction, normalization, Sysmon parsing and report generation.
- Windows adapters, native firewall COM, Authenticode cache and publisher checks.
- Win32 table alignment/bounds helpers, event-log handle ownership and FFI
  collector contracts.
- Alerts lifecycle, baseline policy and rule toggle regressions.

## Runtime verification

- Release binary launched with a clean local data directory.
- Initial baseline created and persisted with real sources.
- Real sources healthy: processes, network, services, tasks, startup, drivers,
  Defender, firewall, System/Application/Defender/PowerShell/WMI event logs.
- Security log reported `Unauthorized`; Sysmon `Unauthorized` because the
  service/driver are running but the Operational channel is not readable to the
  standard user.
- Task Scheduler Operational is enabled and readable: a 40-second isolated run
  stored 50 records and marked `eventlog:Microsoft-Windows-TaskScheduler/Operational`
  `Healthy` (1,192 records present; latest event ID 140).
- Elevated read-only verification on 2026-11-25: Sysmon readable (32,112
  records; 100 new events stored; source `Healthy`), Security readable (25,798
  records; 6,531 events stored; source `Healthy`), Task Scheduler 1,316 records.
  The standard-user run still reports Sysmon and Security as `Unauthorized`.
- Signature coverage from the clean release run: services 304 valid / 1 unsigned
  / 4 unknown; drivers 446 valid; tasks 14 valid; startup 9 valid / 1 missing
  target. Publisher names included Microsoft, Mozilla, Dolby, Acer and others.
- 15-minute hidden-window soak: 0 alerts, working set 41.59 MB at start and end,
  private memory 15.45 MB at start and end, SQLite 1.27→3.00 MB, WAL 0 after close.
- Installer silent install/uninstall created and removed the HKCU uninstall key,
  Start Menu shortcut and isolated install directory.
- No Windows security setting was changed by this repository or its test run.
  A self-signed development code-signing certificate was created in the current-user
  certificate store and exported to `%USERPROFILE%\Sentinel-local-sig` at the
  repository owner’s request. It is not trusted by Windows.
  The installer test created only its own per-user uninstall key and shortcut,
  then removed both; no service, driver or scheduled task was created. Sysmon was
  activated outside this repository; the app only observed the running service
  and the unauthorized channel.
- Detection smoke test from an earlier debug build fired `SL-0001` on a harmless
  unsigned sample copied to `%TEMP%`; the sample did not persist and no response
  action was available.

## Untested in this environment

- Live rule triggering on real Sysmon/Security events. Ingestion and
  normalization are verified, but no live attack scenario was generated.
- `restart_as_admin` and the fixed `apply_coverage_action` commands were not
  executed in this environment; UAC/admin consent was not given during the test
  session. The UI and command validation are E2E/compile-tested only.
- Windows toast delivery was verified by the owner with the test-notification
  action. The click/focus handoff remains E2E-tested; Action Center behavior is
  not guaranteed.
- The `Chrome_WidgetWin_0` unregister warning that appears when the WebView2
  process closes in `tauri dev` is WebView2 teardown noise, not an application
  error; it does not affect release builds or persisted data.
- Multi-day retention/database growth; the recorded soak is short and isolated (15 minutes).
