use std::time::Duration;

use crate::cpu_ledger::CpuLedger;
use crate::process_row::ProcessRow;
use crate::sample_tree_cpu::sample_tree_cpu;

fn row(pid: u32, ppid: u32, pgid: u32, millis: u64) -> ProcessRow {
    ProcessRow { pid, ppid, pgid, zombie: false, cpu: Duration::from_millis(millis) }
}

#[test]
fn counts_the_root_its_children_and_its_reparented_group_members_but_no_stranger() {
    // 100 is the root; 101 its child; 150 a reparented member of group 100; 300 a stranger under init.
    let rows = [row(100, 1, 100, 1000), row(101, 100, 100, 200), row(150, 1, 100, 30), row(300, 1, 300, 9000)];
    let mut ledger = CpuLedger::default();
    assert_eq!(sample_tree_cpu(&mut ledger, &rows, 100), Duration::from_millis(1230));
}

#[test]
fn a_later_sample_adds_to_the_same_ledger() {
    let mut ledger = CpuLedger::default();
    sample_tree_cpu(&mut ledger, &[row(100, 1, 100, 1000), row(101, 100, 100, 500)], 100);
    // 101 has ended; its last reading stays counted.
    assert_eq!(sample_tree_cpu(&mut ledger, &[row(100, 1, 100, 1200)], 100), Duration::from_millis(1700));
}
