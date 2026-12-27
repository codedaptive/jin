use std::collections::HashMap;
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
use crate::stop_members::stop_members;
use crate::term_rounds::term_rounds;
use crate::tree_rows::tree_rows;

pub(crate) fn stop_tree(
    child: &mut Child,
    spec: &crate::RunSpec,
    initial: Option<&[ProcessRow]>,
    traced: &dyn Fn() -> Vec<u32>,
    root_reaped: bool,
    starts: &mut HashMap<u32, u128>,
) -> io::Result<ExitStatus> {
    let root = child.id();
    let signal_root = (!root_reaped).then_some(root);
    let recorded = root_reaped.then(|| starts.keys().copied().collect::<Vec<_>>());
    let live = |rows: &[ProcessRow]| {
        let known = traced();
        #[cfg(target_os = "macos")]
        let mut known = known;
        #[cfg(target_os = "macos")]
        if !root_reaped && rows.is_empty() {
            known.extend(crate::macos::processes::group(root));
        }
        stop_members(rows, root, recorded.as_deref(), known)
    };
    let snapshot = || live(&read_process_table().unwrap_or_default());
    let mut tree = tree_rows(initial, LISTED_AT_ONCE).map_or_else(snapshot, live);
    if initial.is_none() || !tree.is_empty() || !LISTED_AT_ONCE {
        let mut signal_each = |pids: &[u32], signal| {
            let descendants: Vec<_> = pids.iter().copied().filter(|&pid| pid != root).collect();
            let checked = crate::same_start::same_start(
                &descendants, starts, &crate::process_start_at::process_start_at,
            );
            let unreaped = signal_root.filter(|pid| pids.contains(pid));
            for pid in checked.into_iter().chain(unreaped).filter_map(NonZeroU32::new) {
                let _ = run(&signal_cmd(pid, signal));
            }
        };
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
