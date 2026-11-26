# Unsafe Code Policy

Sentinel Local is a read-only Windows monitor. Most `unsafe` code exists only
because Win32 APIs are raw FFI. This policy keeps that surface small, reviewed
and auditable. It does not permit changes to Defender, Firewall, UAC, audit
policy, event channels or Sysmon configuration.

## Classification

Every `unsafe` site must be classified in review as one of:

- **Removable**: a safe standard-library or crate API has the same behavior.
- **Encapsulatable**: required internally, but hidden behind a safe function,
  type, or RAII guard.
- **Necessary**: raw pointers, handles, COM or FFI contracts are unavoidable.
- **Suspicious**: safety conditions are unclear or potentially violated. A
  suspicious site must be fixed or documented with an owner and rationale.

## Allowed locations

New `unsafe` code is allowed only at the Windows FFI boundary:

- `crates/sentinel-windows/src/`
- `crates/sentinel-eventlog/src/`
- `apps/desktop/src-tauri/src/commands/system.rs`

All other crates use `#![forbid(unsafe_code)]`. Adding a new file to this list
requires review and an entry in `docs/UNSAFE-AUDIT.md`.

## Mandatory rules

1. Every `unsafe` block must be preceded by a `// SAFETY:` comment that states:
   - why the pointer or handle is valid;
   - why alignment and length are correct;
   - how long the referenced memory or handle remains alive;
   - who owns the handle and how it is released.
2. Win32 handles are owned by `windows::core::Owned<T>` or another `Drop`
   guard. Do not close a handle manually outside its `Drop` implementation.
3. Variable-length Win32 tables must use an over-aligned buffer (`Vec<u32>` or
   `Vec<usize>`, depending on alignment), read the count from the header, and
   validate `offset + count * size_of::<Row>() <= used_bytes` before
   `std::slice::from_raw_parts`.
4. Never create a reference to a Windows structure at a possibly unaligned
   address. Use aligned storage or `ptr::read_unaligned` when appropriate.
5. `WINTRUST_DATA` and `WINTRUST_FILE_INFO` must stay at stable addresses until
   the WinTrust state is closed. Keep them boxed or otherwise pinned, and close
   the state in `Drop` even when verification fails.
6. COM must be initialized on the calling thread and balanced with
   `CoUninitialize`, including `S_FALSE`. Prefer an RAII apartment guard.
7. Read a union field only after checking the exact discriminant. In
   particular, reject `EVT_VARIANT_TYPE_ARRAY` before reading `BooleanVal`.
8. `static mut`, `transmute`, `unsafe impl`, custom global allocators and raw
   pointer arithmetic outside the FFI helpers require explicit architecture
   approval and tests.
9. Every `unsafe` wrapper needs a unit or integration test. Tests must be
   read-only and must not require elevation.
10. Keep the full inventory in `docs/UNSAFE-AUDIT.md` current when unsafe code
    is added, moved or removed.

## Lints and CI

The workspace denies unsafe operations inside `unsafe fn` bodies and warns on
undocumented unsafe blocks:

```toml
[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "deny"

[workspace.lints.clippy]
undocumented_unsafe_blocks = "warn"
```

CI runs Clippy with `-D warnings`, so a missing `// SAFETY:` comment fails the
build. Safe crates additionally use `#![forbid(unsafe_code)]`.

## Testing and tools

- `cargo test --workspace` runs the Windows integration tests.
- `cargo clippy --workspace --all-targets -- -D warnings` is mandatory.
- Miri cannot execute Win32 FFI calls. It may be used for pure helper functions
  only; it is not a gate for the collectors.
- For FFI paths, prefer targeted integration tests, fault injection for
  malformed tables, handle-count stress tests and, when available, ASan or
  Application Verifier.

## Review checklist

- [ ] Is the `unsafe` block still necessary?
- [ ] Is there a safe alternative with the same behavior?
- [ ] Does the `SAFETY` comment cover pointer, alignment, length, lifetime and
      ownership?
- [ ] Is the handle owned by a guard?
- [ ] Are table counts and buffer sizes validated?
- [ ] Is the code covered by a test?
- [ ] Is `docs/UNSAFE-AUDIT.md` updated?
- [ ] Are Windows settings and permissions unchanged?
