use std::time::Duration;

use crate::cpu_ledger::CpuLedger;
use crate::process_row::ProcessRow;

fn row(pid: u32, millis: u64) -> ProcessRow {
    ProcessRow { pid, ppid: 1, pgid: pid, zombie: false, cpu: Duration::from_millis(millis) }
}

#[test]
fn empty_ledger_totals_zero() {
    assert_eq!(CpuLedger::default().total(), Duration::ZERO);
}

#[test]
fn total_is_the_sum_of_the_latest_reading_per_pid() {
    let mut ledger = CpuLedger::default();
    ledger.record(&[row(10, 1500), row(11, 250)], &[10, 11]);
    ledger.record(&[row(10, 2000)], &[10]);
    assert_eq!(ledger.total(), Duration::from_millis(2250));
}

#[test]
fn total_never_drops_when_a_child_ends() {
    let mut ledger = CpuLedger::default();
    ledger.record(&[row(10, 1000), row(11, 3000)], &[10, 11]);
    ledger.record(&[row(10, 1100)], &[10]);
    assert_eq!(ledger.total(), Duration::from_millis(4100));
}

#[test]
fn total_adds_the_bank_to_the_held_readings() {
    let mut ledger = CpuLedger::default();
    ledger.record(&[row(10, 4000), row(11, 500)], &[10, 11]);
    // pid 10 reused: 4 s banked, the new process holds 200 ms.
    ledger.record(&[row(10, 200), row(11, 600)], &[10, 11]);
    assert_eq!(ledger.total(), Duration::from_millis(4800));
}
