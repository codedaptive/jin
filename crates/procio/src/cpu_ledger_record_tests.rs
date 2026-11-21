use std::collections::HashMap;
use std::time::Duration;

use crate::cpu_ledger::CpuLedger;
use crate::process_row::ProcessRow;

fn row(pid: u32, secs: u64) -> ProcessRow {
    ProcessRow { pid, ppid: 1, pgid: pid, zombie: false, cpu: Duration::from_secs(secs) }
}

#[test]
fn records_only_pids_in_the_tree() {
    let mut ledger = CpuLedger::default();
    ledger.record(&[row(10, 3), row(11, 4), row(99, 50)], &[10, 11]);
    assert_eq!(ledger.held, HashMap::from([(10, Duration::from_secs(3)), (11, Duration::from_secs(4))]));
    assert_eq!(ledger.banked, Duration::ZERO);
}

#[test]
fn a_rising_reading_replaces_the_held_one_without_banking() {
    let mut ledger = CpuLedger::default();
    ledger.record(&[row(10, 2)], &[10]);
    ledger.record(&[row(10, 5)], &[10]);
    assert_eq!(ledger.held, HashMap::from([(10, Duration::from_secs(5))]));
    assert_eq!(ledger.banked, Duration::ZERO);
    assert_eq!(ledger.total(), Duration::from_secs(5));
}

#[test]
fn a_lower_reading_is_a_new_process_and_banks_the_old_one() {
    let mut ledger = CpuLedger::default();
    ledger.record(&[row(10, 5)], &[10]);
    ledger.record(&[row(10, 1)], &[10]);
    assert_eq!(ledger.banked, Duration::from_secs(5));
    assert_eq!(ledger.held, HashMap::from([(10, Duration::from_secs(1))]));
    assert_eq!(ledger.total(), Duration::from_secs(6));
    ledger.record(&[row(10, 3)], &[10]);
    assert_eq!(ledger.total(), Duration::from_secs(8));
}

#[test]
fn an_ended_process_keeps_its_last_reading() {
    let mut ledger = CpuLedger::default();
    ledger.record(&[row(10, 5), row(11, 2)], &[10, 11]);
    ledger.record(&[row(10, 7)], &[10]);
    assert_eq!(ledger.held, HashMap::from([(10, Duration::from_secs(7)), (11, Duration::from_secs(2))]));
}
