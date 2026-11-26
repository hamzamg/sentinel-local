# Tests

Rust tests live beside their crates:

| Area | Location |
|---|---|
| Redaction, path scope, risk, time, util | `crates/sentinel-core` |
| Storage migrations, dedup, retention, backup | `crates/sentinel-storage/tests` |
| Rule loading and 12 synthetic scenarios | `crates/sentinel-rules` |
| Event XML normalization and Sysmon fixtures | `crates/sentinel-normalizer`, `crates/sentinel-sysmon` |
| Live Event Log read-only smoke | `crates/sentinel-eventlog` |
| Report formatting/atomic write | `crates/sentinel-reports` |
| Frontend formatting/i18n/router | `apps/desktop/src/**/*.test.ts` |

## Safety rules for tests

- **Never** create, download or execute real malware.
- Use synthetic event XML, synthetic facts and temporary SQLite databases.
- Do not change Windows settings, event channels, Defender or firewall from a test.
- The `collect_smoke` and `sleepy_sample` examples are read-only or harmless local programs; do not add destructive behavior.

## Run

```powershell
cargo test --workspace
cd apps/desktop
bun run test
```
