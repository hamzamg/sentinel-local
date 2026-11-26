# Security Policy

## Supported version

This is the initial local build (`0.1.0`). Security fixes are applied to the current branch only. There is no auto-update mechanism in v1.

## Reporting a vulnerability

Report security issues privately to the maintainer of this repository. Do not publish exploit details, credentials or personal telemetry in a public issue.

Include:

- affected version/commit,
- a minimal reproduction using synthetic data,
- impact and prerequisites,
- whether the issue requires local administrator access,
- suggested mitigation if known.

## Product safety invariants

Sentinel Local must never:

- disable or bypass Microsoft Defender, Windows Firewall or UAC;
- add Defender exclusions for itself;
- install Sysmon, services, drivers, scheduled tasks or startup entries;
- create persistence or hide its processes/files;
- kill, suspend, delete, quarantine or modify user processes/files;
- modify audit policy, event-log sizes or channels automatically, or without an
  explicit elevated Settings confirmation using the fixed allowlisted action;
- listen on a network port or send telemetry to the Internet;
- grant the WebView shell, broad filesystem, process-execution or arbitrary SQL access.

A change that violates one of these invariants is a security regression.

## Data handling

- All telemetry is local.
- Command lines and arguments are redacted before persistence.
- The only Windows-changing surface is the admin-only coverage approval flow:
  fixed Task Scheduler/audit commands, an exact phrase, an audit-policy backup,
  and a local audit-log entry. The WebView cannot provide a free-form command.
- Defender exclusion values and WMI consumer bodies are not stored.
- Evidence export is explicit and previewed.
- The database is not encrypted; host disk protection is outside this application.

## Dependency and release checks

Before a release:

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `bunx biome check .`
5. `bun run test`
6. `bun run test:e2e`
7. `bun run build`
8. Review `bun.lock` and `Cargo.lock` changes.
9. Run `cargo audit` and `bun audit` where available and record results.
10. Review Tauri capabilities and CSP.
11. Confirm no command in `docs/approvals/` was executed without explicit approval.

Release binaries are unsigned unless a trusted code-signing certificate is supplied. Do not claim a signature that does not exist.
