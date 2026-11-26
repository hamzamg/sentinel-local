# Security Boundaries — Sentinel Local

## 1. What the product is

A local, read-only-by-default security monitoring and evidence-explanation tool for one Windows 11 endpoint. It complements Microsoft Defender and Windows Firewall; it does not replace them. Optional coverage changes are explicit, elevated and fixed.

## 2. What it does not do

- No antivirus, remediation, quarantine, process termination, file deletion or service disablement.
- No packet capture, TLS decryption, DNS interception, memory reading, keylogging, screen capture or browser-data collection.
- No automatic Windows settings changes: Defender preferences, firewall rules, audit policy, event log sizes, registry, services, tasks, startup, UAC or Execution Policy. The explicit admin-only coverage approval flow is the only exception, and it is limited to fixed Task Scheduler/audit commands.
- No Sysmon service activation, configuration or feature enablement. A separate
  approval package exists in `docs/approvals/`; it is not executed by the app.
- No privileged Windows service or driver.
- No network listener, HTTP server or cloud backend.
- No external reputation, GeoIP, VirusTotal, LLM or telemetry calls.
- No persistence/stealth behavior.
- No automatic update in v1.
- No guarantee of detecting every compromise.

## 3. Permissions model

| Capability | Default | Notes |
|---|---|---|
| Standard user | Yes | Process/network snapshots, services, startup, tasks, drivers, Defender status, readable event logs |
| Administrator / Event Log Readers | Optional, user-approved | Required for Security log, Sysmon channel and coverage approvals. The app only elevates after pressing “Restart as administrator”. |
| Sysmon | Optional, separate approval | Provides event-driven process/network/registry telemetry |
| Network access | **None** | The app makes no outbound connections |

The application runs as the current user. It does not request elevation at startup and does not create a privileged service. If a source requires elevation, the UI shows `Unauthorized` with a remediation note; the user decides whether to grant access.

## 4. Tauri/WebView boundary

- WebView is untrusted relative to Rust.
- Only commands registered in `src-tauri/src/lib.rs` / implemented in `src-tauri/src/commands.rs` are exposed.
- Capability permissions: `core:default` plus `notification:allow-show` only. No `shell`, broad `fs`, `process`, `http` or remote-content permissions.
- CSP: `default-src 'self'`; no `unsafe-eval`; no frames/objects; scripts only from the bundle; IPC only.
- `style-src 'unsafe-inline'` is limited to CSS custom properties used for width/height of progress bars; no user-supplied HTML.
- React escapes all text. No `dangerouslySetInnerHTML`.
- Every command validates strings, enum values and numeric bounds. SQL is parameterized.
- No path from the WebView is used to read/write a file unless it is first resolved against an application-owned allowlist/database row.
- `set_rule_enabled` accepts only a loaded rule id; the TOML path comes from the
  loaded rule and must canonicalize inside the application rules directory.
- `apply_coverage_action` accepts only an allowlisted action id and a fixed
  confirmation phrase. It requires an elevated token, never accepts a command
  string, backs up audit policy before audit changes, and writes an audit record.
- `restart_as_admin` relaunches only the current executable through Windows
  `runas`; it does not accept a path or arguments from the WebView.

## 5. Data boundary

- Data is stored under `%LOCALAPPDATA%\local.sentinel.monitor`, per user.
- An absolute `SENTINEL_DATA_DIR` process-environment override exists for isolated tests/soak runs. It is never read from the WebView and must not point at a shared or untrusted directory.
- Reports and exports are plain local files; the user is responsible for protecting them.
- Command lines and arguments are redacted before storage. Defender exclusions and WMI consumer bodies are not stored.
- The database is not encrypted. Full-disk encryption is a host-level control; Sentinel Local does not claim to provide it.
- Exports require an explicit preview and action. Nothing is exported automatically.
- No data leaves the machine.

## 6. Evidence integrity

- Inserts are idempotent; checkpoints advance only after commit.
- Every alert links to evidence records by ID and timestamp.
- Settings changes, alert transitions, baseline approvals, exports and retention runs are written to `audit_log`.
- Local administrators can alter SQLite or logs. The application is not a tamper-evident vault and says so.

## 7. Safe failure behavior

| Failure | Behavior |
|---|---|
| Security log unauthorized for standard user | Source `Unauthorized` in the default run; elevated read-only verification succeeded; no repeated prompt |
| Sysmon channel unreadable | Source `Unauthorized`; snapshot mode; lower confidence labels. A running service/driver is not treated as live telemetry until the channel is readable. |
| Event log cleared | Gap recorded; high-severity rule if readable; no silent checkpoint advance |
| SQLite full/corrupt | UI error state; writes rejected; backup/repair instructions; no silent data loss |
| Collector panic/error | Supervisor records health; UI remains responsive; backoff |
| Queue full | Drop counter + health warning; no unbounded memory growth |
| UI command invalid | Typed `Validation` error; no panic |

## 8. Release and supply chain

- Cargo and Bun lockfiles are committed.
- No secrets in the repository or frontend bundle.
- Dependencies are limited to maintained, licensed crates/packages; `cargo audit`/`bun audit` results are recorded before release.
- The current release artifacts are signed with a self-signed development certificate. Windows reports an untrusted root and SmartScreen does not grant publisher reputation. A CA-issued identity is required for public trust; the documentation never claims that signature.
- Tauri capabilities and CSP are reviewed at each release.

## 9. Security reporting

Project-level vulnerabilities should be reported privately to the maintainer, not filed as public exploit details. See `SECURITY.md`.
