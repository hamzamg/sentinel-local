//! Read-only smoke test for the live collectors. Run with:
//! cargo run -p sentinel-collector --example collect_smoke
//!
//! It prints counts and a few redacted fields; it does not write to Windows or
//! the database.

use sentinel_windows::{
    collect_defender, collect_drivers, collect_firewall, collect_network, collect_processes,
    collect_services, collect_startup, collect_system_status, collect_tasks,
};

fn main() {
    let processes = collect_processes().expect("processes");
    println!("processes: {}", processes.len());
    for process in processes.iter().take(3) {
        println!(
            "  pid={} name={} user={:?} path={:?} scope={:?} created={:?}",
            process.pid,
            process.name,
            process.user,
            process.image_path,
            process.path_scope,
            process.creation_time
        );
    }

    let connections = collect_network(&processes).expect("network");
    println!("network: {}", connections.len());
    for connection in connections.iter().take(5) {
        println!(
            "  pid={} {} {}:{} -> {:?}:{:?} state={} external={}",
            connection.pid,
            connection.protocol.as_str(),
            connection.local_address,
            connection.local_port,
            connection.remote_address,
            connection.remote_port,
            connection.state,
            connection.is_external
        );
    }

    let services = collect_services().expect("services");
    println!("services: {}", services.len());
    let startup = collect_startup().expect("startup");
    println!("startup: {}", startup.len());
    let tasks = collect_tasks().expect("tasks");
    println!("tasks: {}", tasks.len());
    let drivers = collect_drivers().expect("drivers");
    println!("drivers: {}", drivers.len());

    if let Ok(status) = collect_system_status() {
        println!(
            "system: {} build {} user={} admin={} secure_boot={:?} sysmon={} security_log={}",
            status.os_name,
            status.build,
            status.user,
            status.is_admin,
            status.secure_boot,
            status.sysmon_present,
            status.security_log_readable
        );
    }
    if let Ok(defender) = collect_defender() {
        println!(
            "defender: available={} mode={} realtime={} antivirus={} tamper={} sig_age={} threats={}",
            defender.available,
            defender.running_mode,
            defender.real_time_protection_enabled,
            defender.antivirus_enabled,
            defender.tamper_protected,
            defender.signature_age_days,
            defender.threats.len()
        );
    }
    if let Ok(firewall) = collect_firewall() {
        println!("firewall profiles: {}", firewall.len());
    }

    for channel in [
        "System",
        "Application",
        "Microsoft-Windows-Windows Defender/Operational",
        "Security",
        "Microsoft-Windows-TaskScheduler/Operational",
    ] {
        match sentinel_eventlog::read_latest(channel, 2) {
            Ok(read) => println!(
                "eventlog {channel}: records={} newest={:?}",
                read.events.len(),
                read.newest_record_id
            ),
            Err(error) => println!("eventlog {channel}: {error}"),
        }
    }
}
