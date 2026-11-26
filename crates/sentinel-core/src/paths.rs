use std::net::IpAddr;

use serde::{Deserialize, Serialize};

/// How exposed or writable an executable's location is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PathScope {
    Windows,
    ProgramFiles,
    DriverStore,
    UserProfile,
    Temp,
    AppData,
    Downloads,
    Public,
    ProgramData,
    Other,
}

impl PathScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::ProgramFiles => "program_files",
            Self::DriverStore => "driver_store",
            Self::UserProfile => "user_profile",
            Self::Temp => "temp",
            Self::AppData => "appdata",
            Self::Downloads => "downloads",
            Self::Public => "public",
            Self::ProgramData => "programdata",
            Self::Other => "other",
        }
    }

    pub fn from_str_lossy(value: &str) -> Self {
        match value {
            "windows" => Self::Windows,
            "program_files" => Self::ProgramFiles,
            "driver_store" => Self::DriverStore,
            "user_profile" => Self::UserProfile,
            "temp" => Self::Temp,
            "appdata" => Self::AppData,
            "downloads" => Self::Downloads,
            "public" => Self::Public,
            "programdata" => Self::ProgramData,
            _ => Self::Other,
        }
    }

    /// Locations where a standard user can normally create or replace files.
    /// This is a heuristic, not a security verdict.
    pub fn is_user_writable(self) -> bool {
        matches!(
            self,
            Self::UserProfile | Self::Temp | Self::AppData | Self::Downloads | Self::Public
        )
    }

    /// Locations that deserve a second look even if not directly user-writable.
    pub fn is_unusual(self) -> bool {
        self.is_user_writable() || matches!(self, Self::ProgramData | Self::Other)
    }

    pub fn is_system_location(self) -> bool {
        matches!(self, Self::Windows | Self::ProgramFiles | Self::DriverStore)
    }
}

/// Expand the small set of environment variables that appear in startup and
/// service paths. Unknown variables are left untouched.
pub fn expand_env_vars(input: &str) -> String {
    if !input.contains('%') {
        return input.to_string();
    }

    let mut output = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && let Some(end) = input[index + 1..].find('%')
        {
            let name = &input[index + 1..index + 1 + end];
            if !name.is_empty()
                && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                && let Ok(value) = std::env::var(name)
            {
                output.push_str(&value);
                index = index + 2 + end;
                continue;
            }
        }
        let ch = input[index..].chars().next().unwrap_or('%');
        output.push(ch);
        index += ch.len_utf8();
    }
    output
}

pub fn normalize_path(path: &str) -> String {
    let expanded = expand_env_vars(path.trim().trim_matches('"'));
    expanded
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

pub fn classify_path(path: &str) -> PathScope {
    let normalized = normalize_path(path);
    if normalized.is_empty() {
        return PathScope::Other;
    }

    if normalized.contains("\\windows\\system32\\driverstore\\") {
        return PathScope::DriverStore;
    }
    if normalized.starts_with("c:\\windows\\")
        || normalized == "c:\\windows"
        || normalized.contains("\\windows\\system32\\")
        || normalized.contains("\\windows\\syswow64\\")
    {
        return PathScope::Windows;
    }
    if normalized.contains("\\appdata\\local\\temp\\")
        || normalized.contains("\\appdata\\local\\temp")
        || normalized.contains("\\windows\\temp\\")
        || normalized.contains("\\temp\\")
    {
        return PathScope::Temp;
    }
    if normalized.contains("\\downloads\\") {
        return PathScope::Downloads;
    }
    if normalized.contains("\\appdata\\") {
        return PathScope::AppData;
    }
    if normalized.starts_with("c:\\users\\public\\") || normalized == "c:\\users\\public" {
        return PathScope::Public;
    }
    if normalized.starts_with("c:\\users\\") {
        return PathScope::UserProfile;
    }
    if normalized.starts_with("c:\\programdata\\") || normalized == "c:\\programdata" {
        return PathScope::ProgramData;
    }
    if normalized.starts_with("c:\\program files\\")
        || normalized.starts_with("c:\\program files (x86)\\")
    {
        return PathScope::ProgramFiles;
    }
    if normalized.contains("\\program files\\") || normalized.contains("\\program files (x86)\\") {
        return PathScope::ProgramFiles;
    }

    PathScope::Other
}

pub fn is_windows_path(path: &str) -> bool {
    classify_path(path) == PathScope::Windows
}

pub fn is_external_address(address: &str) -> bool {
    let Ok(ip) = address.parse::<IpAddr>() else {
        return false;
    };
    match ip {
        IpAddr::V4(v4) => {
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_unspecified()
                || v4.octets()[0] == 100 && (64..=127).contains(&v4.octets()[1]))
        }
        IpAddr::V6(v6) => {
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_unique_local()
                || v6.is_unicast_link_local())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_common_windows_locations() {
        assert_eq!(
            classify_path(r"C:\Windows\System32\svchost.exe"),
            PathScope::Windows
        );
        assert_eq!(
            classify_path(r"C:\Program Files\App\app.exe"),
            PathScope::ProgramFiles
        );
        assert_eq!(
            classify_path(r"C:\Users\analyst\AppData\Local\Temp\a.exe"),
            PathScope::Temp
        );
        assert_eq!(
            classify_path(r"C:\Users\analyst\AppData\Local\Programs\a.exe"),
            PathScope::AppData
        );
        assert_eq!(
            classify_path(r"C:\Users\analyst\Downloads\a.exe"),
            PathScope::Downloads
        );
        assert_eq!(classify_path(r"C:\Users\Public\a.exe"), PathScope::Public);
        assert_eq!(
            classify_path(r"C:\Windows\System32\DriverStore\FileRepository\a.sys"),
            PathScope::DriverStore
        );
        assert_eq!(classify_path(r"D:\Tools\portable.exe"), PathScope::Other);
    }

    #[test]
    fn writable_scope_does_not_include_program_files() {
        assert!(PathScope::Temp.is_user_writable());
        assert!(!PathScope::ProgramFiles.is_user_writable());
        assert!(!PathScope::Windows.is_user_writable());
    }

    #[test]
    fn external_address_handles_private_and_loopback() {
        assert!(!is_external_address("127.0.0.1"));
        assert!(!is_external_address("192.168.1.5"));
        assert!(!is_external_address("10.0.0.8"));
        assert!(!is_external_address("::1"));
        assert!(!is_external_address("fe80::1"));
        assert!(is_external_address("8.8.8.8"));
        assert!(is_external_address("2606:4700:4700::1111"));
        assert!(!is_external_address("not-an-ip"));
    }
}
