use std::time::Duration;

use crate::process_row::ProcessRow;
use crate::tree_of::tree_of;

/// A process in a group of its own (its pgid is its pid), as most processes outside a run are.
fn row(pid: u32, ppid: u32) -> ProcessRow {
    ProcessRow { pid, ppid, pgid: pid, zombie: false, cpu: Duration::ZERO }
}

fn in_group(pid: u32, ppid: u32, pgid: u32) -> ProcessRow {
    ProcessRow { pid, ppid, pgid, zombie: false, cpu: Duration::ZERO }
}

fn position(order: &[u32], pid: u32) -> usize {
    order.iter().position(|&p| p == pid).unwrap()
}

#[test]
fn lists_every_descendant_without_the_root_or_strangers() {
    // 100 -> 101 -> 103, 100 -> 102; 200 is someone else's.
    let rows = [row(1, 0), row(100, 1), row(101, 100), row(102, 100), row(103, 101), row(200, 1)];
    let mut found = tree_of(&rows, 100);
    found.sort();
    assert_eq!(found, [101, 102, 103]);
}

#[test]
fn a_reparented_member_of_the_root_group_is_listed_with_its_children() {
    // 150 was backgrounded by 100's child, which exited: 150 is now under init but still in group 100.
    // 151 is 150's child that left the group; 300 is a stranger under init in its own group.
    let rows = [row(1, 0), in_group(100, 1, 100), in_group(150, 1, 100), row(151, 150), row(300, 1)];
    let mut found = tree_of(&rows, 100);
    found.sort();
    assert_eq!(found, [150, 151]);
}

#[test]
fn a_child_always_comes_before_its_parent() {
    let rows = [row(100, 1), row(101, 100), row(102, 101), row(103, 102), row(104, 101), row(105, 100)];
    let order = tree_of(&rows, 100);
    assert_eq!(order.len(), 5);
    for (child, parent) in [(102, 101), (103, 102), (104, 101)] {
        assert!(position(&order, child) < position(&order, parent), "{order:?}");
    }
}

#[test]
fn a_group_member_comes_before_its_parent_in_either_table_order() {
    // 160 and its child 161 are both reparented members of group 100.
    let parent_first = [in_group(100, 1, 100), in_group(160, 1, 100), in_group(161, 160, 100)];
    let child_first = [in_group(100, 1, 100), in_group(161, 160, 100), in_group(160, 1, 100)];
    assert_eq!(tree_of(&parent_first, 100), [161, 160]);
    assert_eq!(tree_of(&child_first, 100), [161, 160]);
}

#[test]
fn a_process_both_in_the_group_and_under_the_root_is_listed_once() {
    let rows = [in_group(100, 1, 100), in_group(101, 100, 100), in_group(102, 101, 100)];
    assert_eq!(tree_of(&rows, 100), [102, 101]);
}

#[test]
fn a_parent_cycle_ends_and_lists_each_pid_once() {
    let rows = [row(100, 1), row(101, 100), row(102, 101), row(101, 102)];
    let mut found = tree_of(&rows, 100);
    found.sort();
    assert_eq!(found, [101, 102]);
}

#[test]
fn pid_zero_and_one_are_never_listed() {
    // macOS lists the kernel as pid 0 with parent 0, and init as pid 1 with parent 0, both in group 0.
    let rows = [in_group(0, 0, 0), in_group(1, 0, 0), row(50, 1)];
    assert_eq!(tree_of(&rows, 0), Vec::<u32>::new());
}

#[test]
fn a_root_with_no_children_and_no_group_has_none() {
    assert_eq!(tree_of(&[in_group(100, 1, 100)], 100), Vec::<u32>::new());
}
