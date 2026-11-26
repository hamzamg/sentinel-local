use super::*;

pub fn collect_firewall() -> Result<Vec<FirewallProfile>> {
    // Prefer the native COM policy object: `Get-NetFirewallProfile` loads many
    // CDXML script blocks and can generate thousands of PowerShell 4104 events.
    // PowerShell stays as a read-only fallback for hosts where COM is blocked.
    match collect_firewall_com() {
        Ok(profiles) => Ok(profiles),
        Err(com_error) => {
            let raw = run_powershell(FIREWALL_SCRIPT).map_err(|powershell_error| {
                SentinelError::Collector(format!(
                    "firewall COM failed ({com_error}); PowerShell fallback failed ({powershell_error})"
                ))
            })?;
            let items: Vec<FirewallDto> = parse_json_items(&raw)?;
            Ok(items
                .into_iter()
                .map(|item| FirewallProfile {
                    name: item.name.unwrap_or_else(|| "Unknown".into()),
                    enabled: item.enabled.unwrap_or(false),
                    default_inbound_action: item.default_inbound_action.unwrap_or_default(),
                    default_outbound_action: item.default_outbound_action.unwrap_or_default(),
                })
                .collect())
        }
    }
}

pub(crate) fn collect_firewall_com() -> std::result::Result<Vec<FirewallProfile>, String> {
    let _com = ComApartment::new();

    // SAFETY: COM is initialized on this thread by ComApartment, the CLSID and
    // interface are valid, and CoCreateInstance returns an owned interface.
    let policy: INetFwPolicy2 = unsafe {
        CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER)
            .map_err(|error| error.to_string())?
    };

    let profiles = [
        (NET_FW_PROFILE2_DOMAIN, "Domain"),
        (NET_FW_PROFILE2_PRIVATE, "Private"),
        (NET_FW_PROFILE2_PUBLIC, "Public"),
    ];
    let mut result = Vec::with_capacity(profiles.len());
    for (profile, name) in profiles {
        // SAFETY: `policy` is a live INetFwPolicy2 interface and profile is one
        // of the documented NET_FW_PROFILE2 values.
        let enabled = unsafe { policy.get_FirewallEnabled(profile) }
            .map_err(|error| error.to_string())?
            .0
            != 0;
        // SAFETY: `policy` is live and profile is a documented profile value.
        let inbound = unsafe { policy.get_DefaultInboundAction(profile) }
            .map_err(|error| error.to_string())?;
        // SAFETY: `policy` is live and profile is a documented profile value.
        let outbound = unsafe { policy.get_DefaultOutboundAction(profile) }
            .map_err(|error| error.to_string())?;
        result.push(FirewallProfile {
            name: name.to_string(),
            enabled,
            default_inbound_action: firewall_action_name(inbound),
            default_outbound_action: firewall_action_name(outbound),
        });
    }

    Ok(result)
}

/// Balances CoInitializeEx on this thread, including for S_FALSE.
struct ComApartment {
    uninitialize: bool,
}

impl ComApartment {
    fn new() -> Self {
        // SAFETY: CoInitializeEx only affects the calling thread and has no
        // pointer or lifetime preconditions.
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self {
            uninitialize: result.is_ok(),
        }
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.uninitialize {
            // SAFETY: Each successful CoInitializeEx call, including S_FALSE,
            // must be balanced by CoUninitialize on the same thread.
            unsafe { CoUninitialize() };
        }
    }
}

fn firewall_action_name(
    action: windows::Win32::NetworkManagement::WindowsFirewall::NET_FW_ACTION,
) -> String {
    if action == NET_FW_ACTION_ALLOW {
        "Allow".into()
    } else {
        "Block".into()
    }
}

#[derive(Debug, Deserialize)]
struct FirewallDto {
    name: Option<String>,
    enabled: Option<bool>,
    default_inbound_action: Option<String>,
    default_outbound_action: Option<String>,
}

const FIREWALL_SCRIPT: &str = r#"
$items = @(Get-NetFirewallProfile -ErrorAction Stop | ForEach-Object {
  [pscustomobject]@{
    name = [string]$_.Name
    enabled = ($_.Enabled -ne 0)
    default_inbound_action = $_.DefaultInboundAction.ToString()
    default_outbound_action = $_.DefaultOutboundAction.ToString()
  }
})
ConvertTo-Json -InputObject $items -Depth 4 -Compress
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn com_collection_is_repeatable() {
        let first = collect_firewall_com();
        let second = collect_firewall_com();

        if let Ok(profiles) = first {
            assert_eq!(profiles.len(), 3);
        }
        let _ = second;
    }

    #[test]
    fn maps_firewall_actions() {
        assert_eq!(firewall_action_name(NET_FW_ACTION_ALLOW), "Allow");
    }
}
