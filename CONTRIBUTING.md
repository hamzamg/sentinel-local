# Contributing

## Safety is the first review criterion

Do not submit changes that:

- weaken Defender, Firewall, UAC, audit policy or event-log configuration;
- install/configure Sysmon, services, drivers, tasks or startup entries;
- add response actions (kill/delete/quarantine/disable) without a separate approved design;
- add network egress, remote content, telemetry or external reputation calls;
- grant the WebView shell, broad filesystem, process launch or arbitrary SQL permissions;
- store raw command lines or secrets.

If a feature needs a Windows change, document the exact change, impact, verification and rollback, then request explicit approval. It must remain optional and outside the default build.

## Development setup

```powershell
cd apps/desktop
bun install
bun run tauri dev
```

The Rust workspace is at the repository root. The frontend uses Bun, TypeScript strict mode, Tailwind CSS v4 and Biome.

### Git hooks (Lefthook)

Lefthook is installed with the frontend dev dependencies. `bun install` in
`apps/desktop` installs the local Git hooks:

- `pre-commit` formats staged TypeScript and Rust files, re-stages the fixes and
  runs the file-size policy.
- `commit-msg` enforces Conventional Commits through
  `scripts/validation/check-commit-message.mjs`.
- `pre-push` runs the CI-equivalent Biome, TypeScript, Vitest, rustfmt, Clippy
  and `cargo test --workspace` checks.

Hooks are a fast local gate; CI and `Invoke-QualityGate.ps1` remain
authoritative. See `docs/GIT-HOOKS.md` for the configuration, manual runs,
bypass policy and troubleshooting.

## Code style

- Rust: `cargo fmt`, Clippy with `-D warnings`, no `unwrap()` on fallible environment/permission paths.
- TypeScript: strict types, no `any` without a documented reason, Biome line width 100, double quotes, semicolons.
- Comments in code: English. Explanatory documentation: English or Arabic.
- Prefer semantic design tokens over raw colors.
- Keep components and collectors focused; avoid giant files.
- Never commit secrets, local telemetry, raw audit output or generated reports.

### Unsafe code

Read `docs/UNSAFE-POLICY.md` before changing FFI code. In review:

- `unsafe` is allowed only in `sentinel-windows`, `sentinel-eventlog` and the
  UAC command boundary.
- Every block needs a `// SAFETY:` comment covering pointer validity,
  alignment, length, lifetime and ownership.
- Use `windows::core::Owned<T>` or another `Drop` guard for Win32 handles.
- Validate counts and byte lengths before `from_raw_parts`; use over-aligned
  storage for Windows tables and tokens.
- Keep `WINTRUST_DATA` and `WINTRUST_FILE_INFO` at stable addresses until the
  state is closed.
- Add a read-only test for each new unsafe wrapper and update
  `docs/UNSAFE-AUDIT.md`.

### Module size and boundaries

Line count is a review trigger, not a mechanical target. Split at a real
responsibility boundary; do not create `utils` dumping grounds.

| Kind | Soft warning | Hard limit |
|---|---:|---:|
| Rust (`*.rs`) | 400 | 600 |
| TypeScript/TSX (`*.ts`, `*.tsx`) | 300 | 500 |
| CSS (`*.css`) | 300 | 400 |
| Scripts (`*.ps1`, `*.mjs`) | 300 | 500 |

- A file at or above the hard limit must not grow. Split it in the same pull
  request, or add a dated `scripts/validation/file-size-allowlist.json` entry
  with an owner, reason and expiry.
- Keep public APIs in `index.ts`, `mod.rs` or `lib.rs`; preserve import paths
  where practical.
- Move tests with the code. A split commit must not change behavior.
- Generated files and SQL migrations are exempt only by explicit allowlist.
- Run `bun run check:file-sizes` (or the quality gate) before opening a PR.

## Tests

Add tests for parsers, normalization, redaction, rule matching, correlation, scoring, migrations, retention, deduplication and report generation. Use synthetic fixtures only. Do not create or run malware.

Frontend changes should keep `bun run test` passing. User-visible navigation, RTL,
theme or alert-routing changes should also keep `bun run test:e2e` passing. The
E2E suite uses a mocked Tauri IPC bridge and the locally installed Chrome; it does
not read real endpoint data.

## Commit convention

Use Conventional Commits, for example:

```text
feat: add read-only network snapshot collector
fix: preserve open alert evidence during retention
docs: record initial Windows security baseline
test: cover correlated process-to-network chain
```

Do not push or publish without the repository owner's instruction.

## Pull request checklist

- [ ] Safety invariants preserved.
- [ ] No new network egress or broad permission.
- [ ] Tests added/updated and passing.
- [ ] Formatting/Clippy/Biome and file-size policy clean.
- [ ] Lefthook `pre-push` passes locally (or the full quality gate was run).
- [ ] No new code above the hard file-size limit without a dated exception.
- [ ] Docs updated for user-visible behavior.
- [ ] No secrets or raw telemetry committed.
