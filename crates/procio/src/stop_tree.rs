use std::io;
use std::num::NonZeroU32;
use std::process::{Child, ExitStatus};
use std::thread;
use std::time::Instant;

use crate::kill_group_cmd::kill_group_cmd;
use crate::listed_at_once::LISTED_AT_ONCE;
use crate::process_row::ProcessRow;
use crate::read_process_table::read_process_table;
use crate::run;
use crate::signal::Signal;
use crate::signal_cmd::signal_cmd;
use crate::term_rounds::term_rounds;
use crate::tree_of::tree_of;
use crate::tree_rows::tree_rows;

pub(crate) fn stop_tree(
    child: &mut Child,
    spec: &crate::RunSpec,
    initial: Option<&[ProcessRow]>,
    traced: &dyn Fn() -> Vec<u32>,
    root_reaped: bool,
) -> io::Result<ExitStatus> {
    let root = child.id();
    let signal_root = (!root_reaped).then_some(root);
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
    let mut tree = tree_rows(initial, LISTED_AT_ONCE).map_or_else(snapshot, live);
    if initial.is_none() || !tree.is_empty() || !LISTED_AT_ONCE {
        tree.extend(signal_root);
        let deadline = Instant::now() + spec.kill_grace;
        term_rounds(
            tree,
            &mut || snapshot(),
            &mut |pids| signal_each(pids, Signal::Term),
            &mut any_alive,
            &mut || {
                let more = !crate::kill_requested() && Instant::now() < deadline;
                if more {
                    thread::sleep(spec.tick);
                }
                more
            },
        );
        let mut kill = snapshot();
        kill.extend(signal_root);
        signal_each(&kill, Signal::Kill);
    }
    if let Some(pgid) = signal_root.and_then(NonZeroU32::new) {
        let _ = run(&kill_group_cmd(pgid));
    }
    child.wait()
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
