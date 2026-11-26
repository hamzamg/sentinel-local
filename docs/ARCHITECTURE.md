# Architecture — Sentinel Local

**Status:** implementation plan approved by the task brief; no Windows instrumentation changes are included.  
**Target:** single Windows 11 x64 endpoint, local-only desktop application.

## 1. Product shape

Sentinel Local is a Tauri 2 desktop application with a Rust backend and a React/TypeScript UI. Rust owns every Windows interaction, normalization step, rule evaluation, storage write and report generation. The WebView is a presentation layer and is treated as less trusted than Rust.

```text
┌──────────────────────────────── WebView (React) ────────────────────────────────┐
│ Pages: Overview · Processes · Network · Services · Startup · Tasks · Drivers     │
│        Timeline · Alerts · Investigations · Reports · Health · Settings          │
│ Typed invoke() only; no shell, filesystem or SQL access                          │
└───────────────────────────────────┬─────────────────────────────────────────────┘
                                    │ Tauri IPC (allowlisted commands)
┌───────────────────────────────────▼─────────────────────────────────────────────┐
│ Rust application service                                                        │
│  · command validation · query paging · settings · alert status transitions      │
│  · collector supervisor · report scheduler · notification dispatch              │
└───────┬───────────────────┬───────────────────┬─────────────────┬───────────────┘
        │                   │                   │                 │
┌───────▼───────┐   ┌───────▼───────┐   ┌───────▼───────┐   ┌─────▼──────────┐
│ sentinel-     │   │ sentinel-     │   │ sentinel-     │   │ sentinel-      │
│ windows       │   │ eventlog      │   │ normalizer    │   │ rules          │
│ snapshots +   │   │ EvtQuery +    │   │ XML → typed   │   │ TOML rules +   │
│ Defender +    │   │ bookmarks     │   │ facts         │   │ correlation    │
│ PS adapters   │   │               │   │ redaction     │   │                │
└───────┬───────┘   └───────┬───────┘   └───────┬───────┘   └─────┬──────────┘
        │                   │                   │                 │
┌───────▼───────────────────▼───────────────────▼─────────────────▼──────────────┐
│ sentinel-collector: bounded queues, intervals, source health, backpressure      │
└───────────────────────────────────┬─────────────────────────────────────────────┘
                                    │
┌───────────────────────────────────▼─────────────────────────────────────────────┐
│ sentinel-storage (SQLite/WAL) · sentinel-baseline · sentinel-alerts · reports    │
│ %LOCALAPPDATA%\local.sentinel.monitor\sentinel.db                                         │
└─────────────────────────────────────────────────────────────────────────────────┘
```

## 2. Crates

| Crate | Responsibility | May not do |
|---|---|---|
| `sentinel-core` | Domain types, severity/score, redaction, path classification, time and ID helpers | Windows calls, SQL |
| `sentinel-windows` | Process/network/host/Defender/firewall/services/tasks/startup/driver collection, native firewall COM policy, file hash, Authenticode/publisher verification, bounded cache, `.lnk` resolution | Rule decisions, UI |
| `sentinel-eventlog` | Read Windows Event Log channels with `EvtQuery`/`EvtNext`/`EvtRender`, checkpoints, gap detection | Channel configuration |
| `sentinel-sysmon` | Detect Sysmon service/channel, parse Sysmon XML fields | Install or configure Sysmon |
| `sentinel-normalizer` | Map native/Sysmon XML to normalized events/facts; redact secrets | Persist directly |
| `sentinel-storage` | Migrations, repositories, retention, backup/restore, audit log | Decide alert severity |
| `sentinel-rules` | Load TOML rules, matchers, correlation windows, risk scoring | Store raw commands verbatim |
| `sentinel-baseline` | Initial/unreviewed baseline, diffs, approvals, trust expirations | Treat baseline as trusted by default |
| `sentinel-alerts` | Alert construction, deduplication, lifecycle transitions, evidence records | Kill/delete/quarantine anything |
| `sentinel-reports` | Daily/weekly Markdown + JSON reports | Send reports anywhere |
| `sentinel-collector` | Supervise collectors, bounded channels, retries, health, report scheduling | Run arbitrary user commands |
| `apps/desktop/src-tauri` | Tauri commands, application state, notification dispatch, pending-alert handoff, capability boundary | Expose raw SQL or unrestricted shell |
| `apps/desktop/src` | React UI only | Access Windows or the database directly |

Some crates are intentionally thin. They exist to make data provenance and testability explicit, not to add layers for their own sake.

## 3. Runtime model

- One Tauri process, standard user by default.
- A Tokio runtime owns:
  - **Collector tasks** (process, network, services/persistence, Defender, event logs).
  - **Single ingestion consumer** reading a bounded `mpsc` channel (capacity 2,048). If full, the producer records a `dropped` counter and a health warning; it never blocks the UI.
  - **Report scheduler** checking for missing daily/weekly reports every 15 minutes.
- SQLite uses WAL, `busy_timeout`, and a `Mutex<Connection>` held only for short transactions. Writers batch where practical.
- All timestamps are stored as UTC RFC 3339 strings; the UI formats local time.
- Each source exposes `HealthState`: `Starting`, `Healthy`, `Degraded`, `Unauthorized`, `Disabled`, `Unavailable`, `Error`. The state includes last success, last error, consecutive failures and a coverage note.
- Retry uses capped exponential backoff (1s → 2s → 5s → 15s → 60s) for transient source errors. Permission and unsupported-API errors do not retry aggressively.

### Collection intervals (defaults, configurable)

| Source | Default | Rationale |
|---|---|---|
| Processes | 7s | Balance between coverage and CPU; short-lived processes can be missed |
| Network | 7s | Snapshot approximation only |
| Services | 60s | Low churn |
| Startup + scheduled tasks | 300s | Low churn; Task Scheduler is readable on the audited host, snapshots remain the fallback |
| Drivers | 300s | Low churn |
| Defender status | 60s | Status changes are infrequent |
| Event logs | 3s long-poll per channel | Event-driven where the channel is readable |
| Reports | check every 15 min | Generate on boundary or after startup |

No hashing or signature check is performed for every process on every cycle. Hashes are computed on demand or for new, user-writable, unsigned candidates, with a fixed file-size cap and explicit timeouts.

## 4. Data model (SQLite)

Migrations are numbered and append-only.

| Table | Key idea |
|---|---|
| `process_observations` | One row per `(pid, creation_time, boot_id)`; first/last seen, redacted command line, signature, hash |
| `process_relationships` | Parent/child edges discovered from snapshots |
| `network_connections` | One row per endpoint tuple + PID; first/last seen; no payload |
| `dns_queries` | Reserved for Sysmon DNS events; empty without Sysmon |
| `service_snapshots` | Current service state with first/last seen and content hash |
| `scheduled_task_snapshots` | Current non-Microsoft task state; action executable redacted |
| `startup_entries` | Registry/startup-folder items; target executable redacted |
| `driver_observations` | Current drivers with path and signature state |
| `security_events` | Normalized event log/snapshot facts; redacted JSON payload |
| `alerts` | Rule, severity, score, confidence, dedup key, lifecycle |
| `alert_evidence` | Event/fact references with human-readable summaries |
| `baselines` / `baseline_items` | Immutable baseline versions; unreviewed items |
| `trusted_items` | Explicit approvals with reason and optional expiry |
| `detection_rules` | Loaded rule metadata, version and content hash |
| `collection_checkpoints` | Last event record per channel, gap counter |
| `application_settings` | Key/value JSON settings |
| `audit_log` | Local application audit trail: settings changes, alert transitions, retention, exports |

Indexes: timestamp, event kind, rule/severity/status, process identity, entity key, alert dedup key. Retention defaults to 30 days; alerts linked to open cases are never pruned. A retention run writes a summary to `audit_log`.

## 5. Event pipeline

```text
snapshot / EvtQuery XML
  → parse (roxmltree)
  → normalize to NormalizedEvent or Fact
  → redact secrets in command lines and arguments
  → persist (idempotent insert by source ID)
  → evaluate enabled rules
  → deduplicate and create/update alert + evidence
  → notify (High/Critical only)
  → UI query / report query
```

Checkpoints are updated only after a batch is committed. A failed commit leaves the checkpoint unchanged; the next poll may re-read records, and idempotent keys prevent duplicates. If the newest record is older than the saved checkpoint (log cleared or rolled back), the collector records a **gap** rather than pretending continuity.

## 6. Tauri boundary

Allowed commands are enumerated in `src-tauri/src/commands`. Every command:

- Accepts typed structs with bounded strings/limits.
- Validates enum values and clamps page sizes (1–200).
- Reads only from SQLite or allowlisted application paths.
- Never accepts a shell command, executable path to run, arbitrary SQL, or arbitrary filesystem path.
- Returns typed response envelopes with user-safe errors.

Capabilities include only `core:default` and a narrow notification permission. No `shell:allow-execute`, no broad filesystem/process/dialog permissions, no remote content. The CSP disallows `unsafe-eval`, frames, objects and remote scripts; `style-src 'unsafe-inline'` is retained only because the bundled UI uses CSS custom properties for progress widths.

## 7. Reports and evidence

Reports are written under `%LOCALAPPDATA%\local.sentinel.monitor\reports\daily|weekly\`. Evidence export writes to `%LOCALAPPDATA%\local.sentinel.monitor\exports\` after an explicit preview. The backend allowlists the export root, generates the filename, and never accepts a path from the WebView. Command lines are redacted before storage, display, report generation and export.

## 8. Deliberate non-goals

- No antivirus engine, packet capture, TLS inspection, memory scanning or kernel driver.
- No autonomous response (no kill/delete/quarantine/disable).
- No cloud service, external reputation, GeoIP or LLM calls.
- No Windows configuration changes from the application.
- No claim of complete compromise detection.
