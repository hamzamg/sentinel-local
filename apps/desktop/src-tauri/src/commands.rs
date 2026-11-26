#![allow(unused_imports)]

use std::io::Read;
use std::process::Stdio;
use std::sync::atomic::Ordering;
use std::time::Duration;

use chrono::{Local, NaiveDate, Utc};
use sentinel_core::model::{
    Alert, AlertStatus, AppSettings, BaselineItem, BaselineSummary, DefenderStatus, EventRecord,
    FirewallProfile, NetworkConnection, Overview, Paged, ProcessInfo, ReportEntry, Severity,
    SourceHealth, SystemStatus, TrustedItem,
};
use sentinel_core::time::{now_utc, to_db_time};
use sentinel_core::{Result as CoreResult, SentinelError};
use sentinel_storage::{AlertFilter, EventFilter};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Threading::{INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HRESULT, PCWSTR};

use crate::state::{AppState, ensure_path_within};

mod alerts;
mod backups;
mod baseline;
mod coverage;
mod diagnostics;
mod events;
mod network;
mod persistence;
mod processes;
mod reports;
mod rules;
mod system;

pub use alerts::*;
pub use backups::*;
pub use baseline::*;
pub use coverage::*;
pub use diagnostics::*;
pub use events::*;
pub use network::*;
pub use persistence::*;
pub use processes::*;
pub use reports::*;
pub use rules::*;
pub use system::*;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: String,
    pub message: String,
}

impl From<SentinelError> for CommandError {
    fn from(error: SentinelError) -> Self {
        Self {
            code: error.code().to_string(),
            message: error.to_string(),
        }
    }
}

impl From<std::io::Error> for CommandError {
    fn from(error: std::io::Error) -> Self {
        Self {
            code: "io_error".into(),
            message: error.to_string(),
        }
    }
}

pub type CommandResult<T> = std::result::Result<T, CommandError>;

fn result<T>(value: CoreResult<T>) -> CommandResult<T> {
    value.map_err(CommandError::from)
}

fn limit(value: Option<i64>, default: i64) -> i64 {
    value.unwrap_or(default).clamp(1, 200)
}

fn offset(value: Option<i64>) -> i64 {
    value.unwrap_or(0).max(0)
}

fn text(value: &str, max: usize) -> CommandResult<String> {
    let value = value.trim();
    if value.len() > max {
        return Err(CommandError {
            code: "validation_error".into(),
            message: "input is too long".into(),
        });
    }
    Ok(value.to_string())
}
