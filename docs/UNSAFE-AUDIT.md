# Unsafe Audit Ledger

Baseline audit date: 2026-11-25, before the hardening pass. This ledger records
the remaining unsafe boundaries after the pass. It is not a permission to add
unsafe code; see `docs/UNSAFE-POLICY.md`.

## Baseline summary

- Rust files scanned: 109.
- Baseline unsafe occurrences: 65 in 7 files (64 blocks plus one `unsafe fn`).
- Crates with unsafe code: `sentinel-windows`, `sentinel-eventlog` and the
  Tauri command boundary.
- No `static mut`, `unsafe impl`, `transmute` or hand-written `extern` blocks.

## Remaining boundaries

| Area | File | Why unsafe remains | Control |
|---|---|---|---|
| WinTrust | `crates/sentinel-windows/src/signature/trust.rs` | Raw `WINTRUST_DATA`, certificate and provider pointers | Boxed state, `Drop` close, null checks |
| TCP/UDP tables | `crates/sentinel-windows/src/network/tables.rs` | `GetExtendedTcpTable`/`GetExtendedUdpTable` return counted C arrays | Aligned storage and checked row parser in `win32.rs` |
| Process/token | `crates/sentinel-windows/src/processes.rs` | Toolhelp, process, token and SID APIs | `Owned<HANDLE>`, aligned token storage, size checks |
| Event Log | `crates/sentinel-eventlog/src/lib.rs` | `EvtQuery`/`EvtNext`/`EvtRender`/channel config | Owned batch handles, type check, bounded render buffer |
| Event handles | `crates/sentinel-eventlog/src/handle.rs` | `EvtClose` ownership transfer | `windows::core::Owned<EVT_HANDLE>` |
| Firewall COM | `crates/sentinel-windows/src/adapters/firewall.rs` | COM apartment and `INetFwPolicy2` calls | RAII apartment guard, HRESULT checks |
| UAC relaunch | `apps/desktop/src-tauri/src/commands/system.rs` | `ShellExecuteExW`, process handle and waiter thread | GUI-subsystem binary, `SHELLEXECUTEINFOW` validation, wide path; raw handle ownership transferred once into `Owned<HANDLE>` in the waiter thread |
| Admin check | `crates/sentinel-windows/src/lib.rs` | `IsUserAnAdmin` FFI | Single no-precondition call |

## Notes

- `crates/sentinel-windows/src/win32.rs` owns the only generic
  `from_raw_parts` boundary for Windows counted tables; `network/tables.rs`
  contains the four table-specific API calls.
- The hardening pass added `win32.rs`, `network/tables.rs`, `signature/trust.rs`
  and `handle.rs` to keep each unsafe contract small and testable.
- `signature/trust.rs` keeps `WINTRUST_DATA` and `WINTRUST_FILE_INFO` boxed so
  WinTrust never observes a moved structure.
- Event Log batches are adopted immediately after `EvtNext`; a render error
  closes every handle in the batch.
- `EVT_VARIANT` is read only when the exact scalar boolean type tag is present.
- Dependency `unsafe` remains in `windows`, `libsqlite3-sys`, `tauri`, `wry`,
  `tao`, `tokio` and `parking_lot`. Those are maintained upstream crates and are
  covered by `cargo audit`; they are not re-audited by this ledger.
