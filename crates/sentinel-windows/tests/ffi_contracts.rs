//! Read-only integration tests for the Win32 collectors.
//!
//! These tests never change Windows settings and never require elevation.

use sentinel_windows::{collect_network, collect_processes};

#[test]
fn process_snapshot_contains_the_current_process() {
    let processes = collect_processes().expect("process snapshot");
    let current_pid = std::process::id();
    let current = processes
        .iter()
        .find(|process| process.pid == current_pid)
        .expect("current process should be present");

    assert!(!current.name.is_empty());
    assert_eq!(current.pid, current_pid);
}

#[test]
fn network_snapshot_is_consistent_with_and_without_processes() {
    let processes = collect_processes().expect("process snapshot");
    let connections = collect_network(&processes).expect("network snapshot");

    for connection in &connections {
        assert!(!connection.state.is_empty());
        assert!(!connection.protocol.as_str().is_empty());
    }

    let without_processes = collect_network(&[]).expect("network snapshot without processes");
    assert!(
        without_processes
            .iter()
            .all(|connection| connection.process_name.as_deref() == Some("unknown"))
    );
}
