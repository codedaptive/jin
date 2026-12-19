//! Stop the process tree while its root still owns the group id.
use std::io;
use std::num::NonZeroU32;
use std::process::{Child, ExitStatus};
use std::thread;
use std::time::Instant;

use crate::kill_group_cmd::kill_group_cmd;
use crate::process_row::ProcessRow;
use crate::read_process_table::read_process_table;
use crate::run;
use crate::signal::Signal;
use crate::signal_cmd::signal_cmd;
use crate::tree_of::tree_of;

/// Stop live children first. Recheck ownership before escalating, including
/// traced children that changed groups and were adopted by init.
pub(crate) fn stop_tree(
    child: &mut Child,
    spec: &crate::RunSpec,
    initial: Option<&[ProcessRow]>,
    traced: &dyn Fn() -> Vec<u32>,
    leftovers: &mut Vec<u32>,
) -> io::Result<ExitStatus> {
    let root = child.id();
    let live = |rows: &[ProcessRow]| {
        let mut known = traced();
        #[cfg(target_os = "macos")]
        if rows.is_empty() {
            known.extend(crate::macos::processes::group(root));
        }
        let mut rows = rows.to_vec();
        // Each adopted child seeds the walk for its own descendants.
        for row in rows.iter_mut().filter(|r| known.contains(&r.pid)) {
            row.pgid = root;
        }
        let mut tree = tree_of(&rows, root);
        tree.retain(|&pid| is_alive(&rows, pid));
        for pid in known.drain(..) {
            if pid > 1 && pid != root && !tree.contains(&pid) {
                tree.push(pid);
            }
        }
        tree
    };
    let snapshot = || live(&read_process_table().unwrap_or_default());
    let mut tree = initial.map_or_else(snapshot, live);
    leftovers.extend_from_slice(&tree);
    if initial.is_none() || !tree.is_empty() {
        tree.push(root);
        signal_each(&tree, Signal::Term);
        let deadline = Instant::now() + spec.kill_grace;
        while Instant::now() < deadline && any_alive(&tree) {
            thread::sleep(spec.tick);
        }
        let mut kill = snapshot();
        leftovers.extend_from_slice(&kill);
        leftovers.sort_unstable();
        leftovers.dedup();
        kill.push(root);
        signal_each(&kill, Signal::Kill);
    }
    if let Some(pgid) = NonZeroU32::new(root) {
        let _ = run(&kill_group_cmd(pgid));
    }
    child.wait()
}

/// Sends `signal` to each pid in order. Every result is dropped: a process may have ended since the snapshot.
fn signal_each(pids: &[u32], signal: Signal) {
    for pid in pids.iter().copied().filter_map(NonZeroU32::new) {
        let _ = run(&signal_cmd(pid, signal));
    }
}

/// Whether any of `pids` is alive in a fresh table; true when the table cannot be read.
fn any_alive(pids: &[u32]) -> bool {
    if let Some(rows) = read_process_table() {
        return pids.iter().any(|&pid| is_alive(&rows, pid));
    }
    #[cfg(target_os = "macos")]
    return pids.iter().any(|&pid| crate::macos::processes::live(pid).is_some());
    #[cfg(not(target_os = "macos"))]
    true
}

/// Alive: listed and not a zombie (a zombie has ended and only waits to be reaped).
fn is_alive(rows: &[ProcessRow], pid: u32) -> bool {
    rows.iter().any(|row| row.pid == pid && !row.zombie)
}
