//! Read-only integration tests for the Windows Event Log reader.

use sentinel_eventlog::{channel_enabled, read_after, read_latest};

#[test]
fn system_channel_is_enabled_and_latest_is_bounded() {
    assert_eq!(channel_enabled("System"), Some(true));

    let read = read_latest("System", 3).expect("System channel should be readable");
    assert!(read.events.len() <= 3);
    assert!(read.events.iter().all(|event| event.record_id > 0));
}

#[test]
fn read_after_only_returns_newer_records() {
    let baseline = read_latest("System", 1).expect("System channel baseline");
    let checkpoint = baseline.newest_record_id.unwrap_or(0);
    let read = read_after("System", checkpoint, 5).expect("incremental System read");

    assert!(read.events.iter().all(|event| event.record_id > checkpoint));
}

#[test]
fn repeated_reads_release_batches() {
    for _ in 0..32 {
        let read = read_latest("System", 1).expect("repeated System read");
        assert!(read.events.len() <= 1);
    }
}
