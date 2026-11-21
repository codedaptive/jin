//! `stop_tree`: stop a run's whole process tree, by process id, never by name.
//!
//! Known limit: the tree is found by parent id in a snapshot of the process table, so a process that left the
//! program's process group and whose parent died before the snapshot (reparented to init) is not reached.
//!
//! No sibling unit tests: it signals real processes, which a unit test may not. Its pure parts (`descendants`,
//! `signal_cmd`, `group_kill_cmd`) have their own; it is proved by the integration tests in `tests/run_logged.rs`.

use std::io;
use std::num::NonZeroU32;
use std::process::{Child, ExitStatus};
use std::thread;
use std::time::{Duration, Instant};

use crate::descendants::descendants;
use crate::group_kill_cmd::group_kill_cmd;
use crate::process_row::ProcessRow;
use crate::read_process_table::read_process_table;
use crate::run;
use crate::signal::Signal;
use crate::signal_cmd::signal_cmd;

/// Sends SIGTERM to every descendant of `child`, children first, then to `child`; waits up to `grace`, polling
/// every `tick`, for all of them to end; then SIGKILLs every one still alive, with any descendant started since
/// the first snapshot, and the child's process group (its id is the child's pid: `command_for` makes the child a
/// group leader). Returns the child's exit status once reaped.
///
/// The child is reaped only at the end, after the group kill: until then its pid, and so its group id, cannot be
/// reused by another process, so neither kill can reach a stranger. An unreadable table counts every process as
/// still alive, so the wait then runs the whole grace.
pub(crate) fn stop_tree(child: &mut Child, grace: Duration, tick: Duration) -> io::Result<ExitStatus> {
    let root = child.id();
    let mut tree = read_process_table().map_or_else(Vec::new, |rows| descendants(&rows, root));
    tree.push(root);
    signal_each(&tree, Signal::Term);
    let deadline = Instant::now() + grace;
    while Instant::now() < deadline && any_alive(&tree) {
        thread::sleep(tick);
    }
    if let Some(rows) = read_process_table() {
        for pid in descendants(&rows, root) {
            if !tree.contains(&pid) {
                tree.insert(0, pid);
            }
        }
        tree.retain(|&pid| pid == root || is_alive(&rows, pid));
    }
    signal_each(&tree, Signal::Kill);
    if let Some(pgid) = NonZeroU32::new(root) {
        let _ = run(&group_kill_cmd(pgid));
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
    read_process_table().is_none_or(|rows| pids.iter().any(|&pid| is_alive(&rows, pid)))
}

/// Alive: listed and not a zombie (a zombie has ended and only waits to be reaped).
fn is_alive(rows: &[ProcessRow], pid: u32) -> bool {
    rows.iter().any(|row| row.pid == pid && !row.zombie)
}
