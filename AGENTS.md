# Agent instructions

Before editing a source file, check its line count and the module-size policy in
`CONTRIBUTING.md`.

- Do not add lines to a file at or above the hard limit (Rust 600, TS/TSX 500,
  CSS 400, scripts 500). Split it first or add a dated allowlist entry.
- Split by domain/responsibility, not arbitrary line ranges. Preserve public
  imports and behavior; move tests with the code.
- Run `bun scripts/validation/check-file-sizes.mjs`, then the relevant tests,
  before committing.
- Read `docs/UNSAFE-POLICY.md` before touching FFI. Keep `unsafe` only at the
  Win32 boundary; every unsafe block needs a `// SAFETY:` comment covering
  pointer, alignment, length, lifetime and ownership. Use `Owned<T>`/RAII for
  handles and never add `static mut`, `transmute`, `unsafe impl` or a custom
  allocator without explicit approval.
- Keep `docs/UNSAFE-AUDIT.md` current when an unsafe site is added, moved or
  removed.
- Never change Defender, Firewall, UAC, audit policy, event channels or Sysmon
  without the explicit approval flow and confirmation phrase. Do not execute
  elevated coverage actions during automated work.
- Commit completed work locally with Conventional Commits; do not push.
