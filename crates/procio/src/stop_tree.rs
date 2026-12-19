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
use crate::stop_requests::remaining_grace;
use crate::tree_of::tree_of;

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
        terminate_with_grace(&tree, spec);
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

fn terminate_with_grace(tree: &[u32], spec: &crate::RunSpec) {
    if remaining_grace(spec.kill_grace).is_zero() {
        return;
    }
    signal_each(tree, Signal::Term);
    let start = Instant::now();
    while any_alive(tree) {
        let left = remaining_grace(spec.kill_grace.saturating_sub(start.elapsed()));
        if left.is_zero() {
            break;
        }
        thread::sleep(spec.tick.min(left));
    }
}

fn signal_each(pids: &[u32], signal: Signal) {
    for pid in pids.iter().copied().filter_map(NonZeroU32::new) {
        let _ = run(&signal_cmd(pid, signal));
    }
}

fn any_alive(pids: &[u32]) -> bool {
    if let Some(rows) = read_process_table() {
        return pids.iter().any(|&pid| is_alive(&rows, pid));
    }
    #[cfg(target_os = "macos")]
    return pids.iter().any(|&pid| crate::macos::processes::live(pid).is_some());
    #[cfg(not(target_os = "macos"))]
    true
}

fn is_alive(rows: &[ProcessRow], pid: u32) -> bool {
    rows.iter().any(|row| row.pid == pid && !row.zombie)
}
