//! `stop_tree`: stop a run's whole process tree, by process id, never by name.
//!
//! It stops a run that Tensile ends (hung, over the limit) and the leftovers of a run whose program has exited (the
//! child is then a zombie, not yet reaped). The tree is found in a snapshot of the process table by `tree_of`: the
//! child's process group and every process under the child or under a group member. Known limit: a process that left
//! the group and was reparented to init before the first snapshot is not reached; one reparented after it but before
//! the fresh read that precedes the KILL gets SIGTERM only.
//!
//! No sibling unit tests: it signals real processes, which a unit test may not. Its pure parts (`tree_of`,
//! `signal_cmd`, `kill_group_cmd`) have their own; it is proved by the integration tests in `tests/run_logged.rs`.

use std::io;
use std::num::NonZeroU32;
use std::process::{Child, ExitStatus};
use std::thread;
use std::time::{Duration, Instant};

use crate::kill_group_cmd::kill_group_cmd;
use crate::process_row::ProcessRow;
use crate::read_process_table::read_process_table;
use crate::signal::Signal;
use crate::signal_cmd::signal_cmd;
use crate::tree_of::tree_of;
use crate::{run, Cmd};

/// The group kill's time limit. `kill` gets no input and ends at once; the bound only stops a stuck `kill` from
/// holding the stop, since `run` waits forever without one. 10 s is far longer than it needs.
const KILL_TIMEOUT: Duration = Duration::from_secs(10);

/// Sends SIGTERM to every process of `child`'s tree in a first snapshot, children first, then to `child`; waits up
/// to `grace`, polling every `tick`, for all of them to end. Then SIGKILLs the tree as a second snapshot shows it
/// (children first, alive ones only), then `child`, then the child's process group (its id is the child's pid:
/// `spawn_logged` makes the child a group leader). When that second snapshot cannot be read, only `child` and the
/// group are killed. Returns the child's exit status once reaped. A tree with nothing alive (a zombie child and no
/// leftovers) skips the wait.
///
/// The child must not be reaped before the call, and is reaped only at the end, after the group kill: until then
/// its pid, and so its group id, cannot be reused by another process, so a tree found at the time of a signal never
/// holds a stranger. First-snapshot pids serve only the TERM and the wait, never the KILL: one that ended during
/// the grace may have been reused by then. An unreadable table counts every process as still alive, so the wait then
/// runs the whole grace.
pub(crate) fn stop_tree(child: &mut Child, grace: Duration, tick: Duration) -> io::Result<ExitStatus> {
    let root = child.id();
    let mut tree = read_process_table().map_or_else(Vec::new, |rows| tree_of(&rows, root));
    tree.push(root);
    signal_each(&tree, Signal::Term);
    let deadline = Instant::now() + grace;
    while Instant::now() < deadline && any_alive(&tree) {
        thread::sleep(tick);
    }
    let mut kill = read_process_table().map_or_else(Vec::new, |rows| {
        tree_of(&rows, root).into_iter().filter(|&pid| is_alive(&rows, pid)).collect()
    });
    kill.push(root);
    signal_each(&kill, Signal::Kill);
    if let Some(pgid) = NonZeroU32::new(root) {
        let _ = run(&Cmd { timeout: Some(KILL_TIMEOUT), ..kill_group_cmd(pgid) });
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
