//! `tree_of`: every process a run started, in the order to stop them.

use std::collections::HashSet;

use crate::process_row::ProcessRow;

/// Every process in `root`'s process group (`pgid == root`: `spawn_logged` makes the root a group leader), plus every
/// process under `root` or under one of those by parent id; `root` itself excluded. A child always comes before its
/// parent, so stopping in this order stops children first. The group is what finds a backgrounded process whose
/// parent has exited: it is reparented (its parent id becomes 1) but keeps the run's group.
///
/// Only safe while `root` is unreaped: until then no other process can take its pid, and so no stranger can have
/// it as a parent or a group id. Pids 0 and 1 (the kernel and init) are never listed or walked, and each pid is
/// walked once, so a table with a parent cycle still ends.
pub(crate) fn tree_of(rows: &[ProcessRow], root: u32) -> Vec<u32> {
    let mut order = Vec::new();
    let mut seen = HashSet::new();
    // (pid, children already pushed): a pid is emitted on its second pop, after everything pushed above it. A pid is
    // marked seen when it is walked, not when it is pushed, so a group member pushed before its own parent is still
    // emitted first, from under that parent.
    let mut stack = vec![(root, false)];
    let group = rows.iter().filter(|row| row.pgid == root && row.pid > 1 && row.pid != root);
    stack.extend(group.map(|row| (row.pid, false)));
    while let Some((pid, expanded)) = stack.pop() {
        if expanded {
            if pid != root {
                order.push(pid);
            }
            continue;
        }
        if !seen.insert(pid) {
            continue;
        }
        stack.push((pid, true));
        for row in rows.iter().filter(|row| row.ppid == pid && row.pid > 1 && !seen.contains(&row.pid)) {
            stack.push((row.pid, false));
        }
    }
    order
}
