//! Raw TCP/UDP owner tables from IP Helper.
//!
//! Each function allocates over-aligned storage and validates the returned
//! `dwNumEntries` before copying rows into Rust values.

use std::ffi::c_void;

use sentinel_core::SentinelError;
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCP6TABLE_OWNER_PID,
    MIB_TCPROW_OWNER_PID, MIB_TCPTABLE_OWNER_PID, MIB_UDP6ROW_OWNER_PID, MIB_UDP6TABLE_OWNER_PID,
    MIB_UDPROW_OWNER_PID, MIB_UDPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
};
use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6};

use crate::win32;

pub(super) fn tcp_v4() -> std::result::Result<Vec<MIB_TCPROW_OWNER_PID>, SentinelError> {
    let mut size = 0u32;
    // SAFETY: A null table pointer asks the API for the required size only; it
    // writes at most the size out-parameter.
    unsafe {
        GetExtendedTcpTable(
            None,
            &mut size,
            false,
            AF_INET.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );
    }
    if size == 0 {
        return Ok(Vec::new());
    }

    let mut storage = win32::u32_storage(size)
        .ok_or_else(|| SentinelError::windows("TCPv4 table size overflow"))?;
    let capacity = std::mem::size_of_val(storage.as_slice());
    let mut used = u32::try_from(capacity)
        .map_err(|_| SentinelError::windows("TCPv4 table buffer exceeds u32"))?;
    // SAFETY: `storage` is u32-aligned and `used` is its exact byte capacity;
    // the API writes at most `used` bytes.
    let status = unsafe {
        GetExtendedTcpTable(
            Some(storage.as_mut_ptr().cast::<c_void>()),
            &mut used,
            false,
            AF_INET.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    };
    if status != 0 {
        return Err(SentinelError::windows(format!(
            "GetExtendedTcpTable(IPv4) status {status}"
        )));
    }

    let count = win32::table_count(&storage)
        .ok_or_else(|| SentinelError::windows("TCPv4 table header missing"))?;
    win32::table_rows(
        count,
        &storage,
        used as usize,
        std::mem::offset_of!(MIB_TCPTABLE_OWNER_PID, table),
    )
    .ok_or_else(|| SentinelError::windows("TCPv4 table count exceeds buffer"))
}

pub(super) fn tcp_v6() -> std::result::Result<Vec<MIB_TCP6ROW_OWNER_PID>, SentinelError> {
    let mut size = 0u32;
    // SAFETY: A null table pointer asks the API for the required size only; it
    // writes at most the size out-parameter.
    unsafe {
        GetExtendedTcpTable(
            None,
            &mut size,
            false,
            AF_INET6.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );
    }
    if size == 0 {
        return Ok(Vec::new());
    }

    let mut storage = win32::u32_storage(size)
        .ok_or_else(|| SentinelError::windows("TCPv6 table size overflow"))?;
    let capacity = std::mem::size_of_val(storage.as_slice());
    let mut used = u32::try_from(capacity)
        .map_err(|_| SentinelError::windows("TCPv6 table buffer exceeds u32"))?;
    // SAFETY: `storage` is u32-aligned and `used` is its exact byte capacity;
    // the API writes at most `used` bytes.
    let status = unsafe {
        GetExtendedTcpTable(
            Some(storage.as_mut_ptr().cast::<c_void>()),
            &mut used,
            false,
            AF_INET6.0 as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    };
    if status != 0 {
        return Err(SentinelError::windows(format!(
            "GetExtendedTcpTable(IPv6) status {status}"
        )));
    }

    let count = win32::table_count(&storage)
        .ok_or_else(|| SentinelError::windows("TCPv6 table header missing"))?;
    win32::table_rows(
        count,
        &storage,
        used as usize,
        std::mem::offset_of!(MIB_TCP6TABLE_OWNER_PID, table),
    )
    .ok_or_else(|| SentinelError::windows("TCPv6 table count exceeds buffer"))
}

pub(super) fn udp_v4() -> std::result::Result<Vec<MIB_UDPROW_OWNER_PID>, SentinelError> {
    let mut size = 0u32;
    // SAFETY: A null table pointer asks the API for the required size only; it
    // writes at most the size out-parameter.
    unsafe {
        GetExtendedUdpTable(
            None,
            &mut size,
            false,
            AF_INET.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        );
    }
    if size == 0 {
        return Ok(Vec::new());
    }

    let mut storage = win32::u32_storage(size)
        .ok_or_else(|| SentinelError::windows("UDPv4 table size overflow"))?;
    let capacity = std::mem::size_of_val(storage.as_slice());
    let mut used = u32::try_from(capacity)
        .map_err(|_| SentinelError::windows("UDPv4 table buffer exceeds u32"))?;
    // SAFETY: `storage` is u32-aligned and `used` is its exact byte capacity;
    // the API writes at most `used` bytes.
    let status = unsafe {
        GetExtendedUdpTable(
            Some(storage.as_mut_ptr().cast::<c_void>()),
            &mut used,
            false,
            AF_INET.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        )
    };
    if status != 0 {
        return Err(SentinelError::windows(format!(
            "GetExtendedUdpTable(IPv4) status {status}"
        )));
    }

    let count = win32::table_count(&storage)
        .ok_or_else(|| SentinelError::windows("UDPv4 table header missing"))?;
    win32::table_rows(
        count,
        &storage,
        used as usize,
        std::mem::offset_of!(MIB_UDPTABLE_OWNER_PID, table),
    )
    .ok_or_else(|| SentinelError::windows("UDPv4 table count exceeds buffer"))
}

pub(super) fn udp_v6() -> std::result::Result<Vec<MIB_UDP6ROW_OWNER_PID>, SentinelError> {
    let mut size = 0u32;
    // SAFETY: A null table pointer asks the API for the required size only; it
    // writes at most the size out-parameter.
    unsafe {
        GetExtendedUdpTable(
            None,
            &mut size,
            false,
            AF_INET6.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        );
    }
    if size == 0 {
        return Ok(Vec::new());
    }

    let mut storage = win32::u32_storage(size)
        .ok_or_else(|| SentinelError::windows("UDPv6 table size overflow"))?;
    let capacity = std::mem::size_of_val(storage.as_slice());
    let mut used = u32::try_from(capacity)
        .map_err(|_| SentinelError::windows("UDPv6 table buffer exceeds u32"))?;
    // SAFETY: `storage` is u32-aligned and `used` is its exact byte capacity;
    // the API writes at most `used` bytes.
    let status = unsafe {
        GetExtendedUdpTable(
            Some(storage.as_mut_ptr().cast::<c_void>()),
            &mut used,
            false,
            AF_INET6.0 as u32,
            UDP_TABLE_OWNER_PID,
            0,
        )
    };
    if status != 0 {
        return Err(SentinelError::windows(format!(
            "GetExtendedUdpTable(IPv6) status {status}"
        )));
    }

    let count = win32::table_count(&storage)
        .ok_or_else(|| SentinelError::windows("UDPv6 table header missing"))?;
    win32::table_rows(
        count,
        &storage,
        used as usize,
        std::mem::offset_of!(MIB_UDP6TABLE_OWNER_PID, table),
    )
    .ok_or_else(|| SentinelError::windows("UDPv6 table count exceeds buffer"))
}
