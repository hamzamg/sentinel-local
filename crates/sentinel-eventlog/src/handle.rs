//! Owned Windows Event Log handles.
//!
//! `EVT_HANDLE` implements `windows_core::Free`, so `Owned` closes it on drop.
//! All handles returned by `EvtQuery` and `EvtNext` must be wrapped immediately
//! after the call succeeds.

use windows::Win32::System::EventLog::EVT_HANDLE;
use windows::core::Owned;

pub(crate) type OwnedEvtHandle = Owned<EVT_HANDLE>;

/// Takes ownership of a handle returned by an Event Log API.
pub(crate) fn own(handle: EVT_HANDLE) -> OwnedEvtHandle {
    // SAFETY: Callers pass a handle returned by EvtQuery or EvtNext and transfer
    // ownership to the guard. Owned closes it exactly once via EvtClose.
    unsafe { Owned::new(handle) }
}
