use std::collections::HashMap;
use std::net::{Ipv4Addr, Ipv6Addr};

use sentinel_core::model::{NetworkConnection, ProcessInfo, Protocol};
use sentinel_core::paths::{PathScope, classify_path, is_external_address};
use sentinel_core::time::now_utc;
use sentinel_core::{Result, SentinelError};

mod tables;

use tables::{tcp_v4, tcp_v6, udp_v4, udp_v6};

/// Snapshot TCP and UDP endpoints and attach process identity from the most
/// recent process snapshot. No payloads are read.
pub fn collect_network(processes: &[ProcessInfo]) -> Result<Vec<NetworkConnection>> {
    let process_map: HashMap<u32, (String, Option<String>)> = processes
        .iter()
        .map(|process| {
            (
                process.pid,
                (process.name.clone(), process.image_path.clone()),
            )
        })
        .collect();
    let now = now_utc();
    let mut result = Vec::new();
    let mut errors = Vec::new();

    match tcp_v4() {
        Ok(rows) => {
            for row in rows {
                result.push(make_connection(
                    row.dwOwningPid,
                    Protocol::Tcp,
                    ipv4(row.dwLocalAddr),
                    port(row.dwLocalPort),
                    Some(ipv4(row.dwRemoteAddr)),
                    Some(port(row.dwRemotePort)),
                    tcp_state(row.dwState),
                    &process_map,
                    now,
                ));
            }
        }
        Err(error) => errors.push(error.to_string()),
    }
    match tcp_v6() {
        Ok(rows) => {
            for row in rows {
                result.push(make_connection(
                    row.dwOwningPid,
                    Protocol::Tcp,
                    ipv6(row.ucLocalAddr),
                    port(row.dwLocalPort),
                    Some(ipv6(row.ucRemoteAddr)),
                    Some(port(row.dwRemotePort)),
                    tcp_state(row.dwState),
                    &process_map,
                    now,
                ));
            }
        }
        Err(error) => errors.push(error.to_string()),
    }
    match udp_v4() {
        Ok(rows) => {
            for row in rows {
                result.push(make_connection(
                    row.dwOwningPid,
                    Protocol::Udp,
                    ipv4(row.dwLocalAddr),
                    port(row.dwLocalPort),
                    None,
                    None,
                    "Listen".to_string(),
                    &process_map,
                    now,
                ));
            }
        }
        Err(error) => errors.push(error.to_string()),
    }
    match udp_v6() {
        Ok(rows) => {
            for row in rows {
                result.push(make_connection(
                    row.dwOwningPid,
                    Protocol::Udp,
                    ipv6(row.ucLocalAddr),
                    port(row.dwLocalPort),
                    None,
                    None,
                    "Listen".to_string(),
                    &process_map,
                    now,
                ));
            }
        }
        Err(error) => errors.push(error.to_string()),
    }

    if result.is_empty() && !errors.is_empty() {
        return Err(SentinelError::windows(format!(
            "network tables unavailable: {}",
            errors.join("; ")
        )));
    }
    result.sort_by(|left, right| {
        right
            .is_external
            .cmp(&left.is_external)
            .then_with(|| left.local_port.cmp(&right.local_port))
    });
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn make_connection(
    pid: u32,
    protocol: Protocol,
    local_address: String,
    local_port: u16,
    remote_address: Option<String>,
    remote_port: Option<u16>,
    state: String,
    processes: &HashMap<u32, (String, Option<String>)>,
    now: chrono::DateTime<chrono::Utc>,
) -> NetworkConnection {
    let (process_name, image_path) = processes
        .get(&pid)
        .cloned()
        .unwrap_or_else(|| ("unknown".to_string(), None));
    let scope = image_path
        .as_deref()
        .map(classify_path)
        .unwrap_or(PathScope::Other);
    let external = remote_address
        .as_deref()
        .map(is_external_address)
        .unwrap_or(false);
    NetworkConnection {
        identity: String::new(),
        pid,
        process_name: Some(process_name),
        image_path,
        protocol,
        local_address,
        local_port,
        remote_address,
        remote_port,
        state,
        first_seen: now,
        last_seen: now,
        session_count: 1,
        path_scope: scope,
        is_external: external,
    }
}

fn ipv4(value: u32) -> String {
    Ipv4Addr::from(value.to_ne_bytes()).to_string()
}

fn ipv6(value: [u8; 16]) -> String {
    Ipv6Addr::from(value).to_string()
}

fn port(value: u32) -> u16 {
    u16::from_be((value & 0xFFFF) as u16)
}

fn tcp_state(value: u32) -> String {
    match value {
        1 => "Closed",
        2 => "Listen",
        3 => "SynSent",
        4 => "SynRcvd",
        5 => "Established",
        6 => "FinWait1",
        7 => "FinWait2",
        8 => "CloseWait",
        9 => "Closing",
        10 => "LastAck",
        11 => "TimeWait",
        12 => "DeleteTCB",
        _ => "Unknown",
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_ipv4_and_port() {
        // 127.0.0.1 stored in network byte order.
        let address = u32::from_ne_bytes([127, 0, 0, 1]);
        assert_eq!(ipv4(address), "127.0.0.1");
        let port_value = u16::from_be(443u16) as u32;
        assert_eq!(port(port_value), 443);
    }

    #[test]
    fn maps_tcp_states() {
        assert_eq!(tcp_state(2), "Listen");
        assert_eq!(tcp_state(5), "Established");
        assert_eq!(tcp_state(99), "Unknown");
    }
}
