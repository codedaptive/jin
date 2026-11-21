use std::time::Duration;

use crate::descendants::descendants;
use crate::process_row::ProcessRow;

fn row(pid: u32, ppid: u32) -> ProcessRow {
    ProcessRow { pid, ppid, zombie: false, cpu: Duration::ZERO }
}

fn position(order: &[u32], pid: u32) -> usize {
    order.iter().position(|&p| p == pid).unwrap()
}

#[test]
fn lists_every_descendant_without_the_root_or_strangers() {
    // 100 -> 101 -> 103, 100 -> 102; 200 is someone else's.
    let rows = [row(1, 0), row(100, 1), row(101, 100), row(102, 100), row(103, 101), row(200, 1)];
    let mut found = descendants(&rows, 100);
    found.sort();
    assert_eq!(found, [101, 102, 103]);
}

#[test]
fn a_child_always_comes_before_its_parent() {
    let rows = [row(100, 1), row(101, 100), row(102, 101), row(103, 102), row(104, 101), row(105, 100)];
    let order = descendants(&rows, 100);
    assert_eq!(order.len(), 5);
    for (child, parent) in [(102, 101), (103, 102), (104, 101)] {
        assert!(position(&order, child) < position(&order, parent), "{order:?}");
    }
}

#[test]
fn a_parent_cycle_ends_and_lists_each_pid_once() {
    let rows = [row(100, 1), row(101, 100), row(102, 101), row(101, 102)];
    let mut found = descendants(&rows, 100);
    found.sort();
    assert_eq!(found, [101, 102]);
}

#[test]
fn pid_zero_and_one_are_never_listed() {
    // macOS lists the kernel as pid 0 with parent 0, and init as pid 1 with parent 0.
    let rows = [row(0, 0), row(1, 0), row(50, 1)];
    assert_eq!(descendants(&rows, 0), Vec::<u32>::new());
}

#[test]
fn a_root_with_no_children_has_none() {
    assert_eq!(descendants(&[row(100, 1)], 100), Vec::<u32>::new());
}
