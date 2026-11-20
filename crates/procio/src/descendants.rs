//! `descendants`: every process under one process, in the order to stop them.

use std::collections::HashSet;

use crate::process_row::ProcessRow;

/// Every process under `root` by parent id, `root` itself excluded, a child always before its parent, so stopping
/// in this order stops children first. Pids 0 and 1 (the kernel and init) are never listed or walked, and each pid
/// is visited once, so a table with a parent cycle still ends.
pub(crate) fn descendants(rows: &[ProcessRow], root: u32) -> Vec<u32> {
    let mut order = Vec::new();
    let mut seen = HashSet::from([root]);
    // (pid, children already pushed): a pid is emitted on its second pop, after everything pushed above it.
    let mut stack = vec![(root, false)];
    while let Some((pid, expanded)) = stack.pop() {
        if expanded {
            if pid != root {
                order.push(pid);
            }
            continue;
        }
        stack.push((pid, true));
        for row in rows.iter().filter(|row| row.ppid == pid && row.pid > 1) {
            if seen.insert(row.pid) {
                stack.push((row.pid, false));
            }
        }
    }
    order
}
