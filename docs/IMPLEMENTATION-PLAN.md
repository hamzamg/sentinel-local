# Implementation Plan — Sentinel Local

**Last updated:** 2026-11-24.

## Milestone A — Audit package (complete)

- [x] Inspect empty workspace; initialize project root.
- [x] Read-only environment discovery.
- [x] Read-only system/Defender/firewall/network/persistence/event-log audit.
- [x] Sanitized summary + raw evidence separation.
- [x] `docs/audit/ENVIRONMENT-AUDIT.md`, `SECURITY-BASELINE.md`, `TOOLS-STATUS.md`.
- [x] No Windows changes.

## Milestone B — Buildable application skeleton (complete)

- [x] Rust workspace and crate boundaries.
- [x] Tauri 2 + React + TypeScript + Vite + Bun.
- [x] Biome, Tailwind v4, semantic tokens, dark/light/system, Arabic/English RTL.
- [x] Minimal Tauri capabilities and CSP.
- [x] SQLite migrations and repositories.
- [x] Overview and Data Sources & Health with real data/empty states.

## Milestone C — Core collectors (complete, snapshot-mode on this host)

- [x] Process snapshots (Windows API).
- [x] TCP/UDP snapshots (IP Helper API).
- [x] Services, tasks, startup, drivers via fixed read-only adapters/registry.
- [x] Defender status (read-only).
- [x] Windows Event Log reader with checkpoints and gaps.
- [x] Sysmon detection/reader (only if pre-existing).

## Milestone D — Analysis and storage (complete)

- [x] Normalizer and secret redaction.
- [x] SQLite persistence and idempotency.
- [x] Baseline (Initial/Unreviewed) and diffs.
- [x] TOML rule load/validation, matcher, correlation, scoring.
- [x] Alerts/evidence/dedup/lifecycle.
- [x] Audit log.

## Milestone E — UI and reports (complete)

- [x] Overview, Processes, Network, Services, Startup, Tasks, Drivers.
- [x] Event Timeline, Alerts, Investigations, Reports, Health, Settings.
- [x] Alert detail with evidence/confidence/false-positive notes.
- [x] Daily/weekly Markdown+JSON reports.
- [x] Arabic/English, theme switching, accessibility, responsive layout.

## Milestone F — Hardening and performance (complete for this build)

- [x] Permission and capability review.
- [x] Dependency cleanup and lockfiles.
- [x] Unit/integration tests (fixtures, PID reuse semantics, duplicates, gaps, retention).
- [x] DB backup/integrity/manual restore.
- [x] Performance measurement (release + development profiles).
- [x] Build/install/uninstall documentation.
- [x] Authenticode/publisher coverage for services, tasks, startup and drivers.
- [x] Startup `.lnk` resolution and notification deep-link handoff.
- [x] Playwright E2E smoke suite.
- [x] NSIS installer built; isolated install/uninstall verified.
- [x] Short isolated soak test recorded; multi-day run still required.
- [x] Release binary build recorded.

## Milestone G — Optional Windows instrumentation (approval package prepared, not executed)

The package is `docs/approvals/`. No command has been run. It covers:

- Sysmon service activation with a reviewed minimal XML config (feature/binary already present).
- Task Scheduler operational channel enablement.
- Security log access (elevation or Event Log Readers).
- Audit policy subcategory enablement.
- Event log size changes.

Each item includes exact command/config, impact, rollback and verification, plus
an approval phrase. None is required for the read-only application. The Sysmon
optional feature/binary is present but the service/channel is absent; activation
still requires the separate approval.

## Definition of Done status

Tracked in `docs/ACCEPTANCE.md`. Any item that cannot be completed must state the blocking environment condition explicitly.
