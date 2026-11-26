//! Read-only Windows collectors and fixed adapters for Sentinel Local.
//!
//! No function in this crate changes a Windows setting, service, task, process,
//! registry value or file. PowerShell adapters execute fixed scripts only.

pub mod adapters;
pub mod hash;
pub mod network;
pub mod processes;
pub mod signature;
pub mod startup;
mod win32;

pub use adapters::{
    collect_command_lines, collect_defender, collect_drivers, collect_firewall, collect_services,
    collect_system_status, collect_tasks,
};
pub use hash::sha256_file;
pub use network::collect_network;
pub use processes::{boot_id, collect_processes};
pub use signature::{verify_signature, verify_signature_cached, verify_signatures_cached};
pub use startup::collect_startup;

/// True when the current process token is elevated (UAC administrator).
pub fn is_user_admin() -> bool {
    // SAFETY: IsUserAnAdmin has no pointer, handle, or lifetime preconditions.
    unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
}
