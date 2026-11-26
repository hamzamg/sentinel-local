#![forbid(unsafe_code)]

//! Shared domain model, redaction and risk primitives for Sentinel Local.
//!
//! This crate deliberately contains no Windows, SQLite or UI code. Those
//! responsibilities live in their own crates so the data contract stays
//! testable and the WebView never owns detection logic.

pub mod error;
pub mod model;
pub mod paths;
pub mod redact;
pub mod risk;
pub mod time;
pub mod util;

pub use error::{Result, SentinelError};
pub use model::*;

/// Application identity used in local paths, reports and logs.
pub const APP_NAME: &str = "Sentinel Local";
pub const APP_ID: &str = "local.sentinel.monitor";
pub const DB_FILE_NAME: &str = "sentinel.db";
pub const DEFAULT_RETENTION_DAYS: u32 = 30;
