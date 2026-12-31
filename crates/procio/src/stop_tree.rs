use std::collections::HashMap;
use std::io;
use std::num::NonZeroU32;
use std::process::{Child, ExitStatus};
use std::time::Instant;

use crate::kill_group_cmd::kill_group_cmd;
use crate::listed_at_once::LISTED_AT_ONCE;
use crate::process_row::ProcessRow;
use crate::read_process_table::read_process_table;
use crate::root_state::RootState;
use crate::run;
use crate::signal::Signal;
use crate::signal_cmd::signal_cmd;
use crate::stop_cause::StopCause;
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
    grace: Option<Instant>,
) -> io::Result<(ExitStatus, bool)> {
    let (mut termed, mut ended) = (false, false);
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
        let clock = || (Instant::now(), crate::kill_requested());
        let signal_each = |pids: &[u32], signal| {
            ended |= ended_before_kill(signal, &mut termed, || signal_root.is_some_and(root_ended));
            let descendants: Vec<_> = pids.iter().copied().filter(|&pid| pid != root).collect();
            let checked = crate::same_start::same_start(
                &descendants, starts, &crate::process_start_at::process_start_at,
            );
            let unreaped = signal_root.filter(|pid| pids.contains(pid));
            for pid in checked.into_iter().chain(unreaped).filter_map(NonZeroU32::new) {
                if signal == Signal::Term && !in_grace(grace, clock()) {
                    break;
                }
                let _ = run(&signal_cmd(pid, signal));
            }
        };
        tree.extend(signal_root);
        signal_tree(tree, grace, snapshot, signal_each, any_alive, clock, |deadline| {
            StopCause::nap(spec.tick, Some(deadline), crate::kill_requested);
        });
    }
    if let Some(pgid) = signal_root.and_then(NonZeroU32::new) {
        let _ = run(&kill_group_cmd(pgid));
    }
    child.wait().map(|status| (status, ended))
}

fn ended_before_kill(signal: Signal, termed: &mut bool, ended: impl FnOnce() -> bool) -> bool {
    let asked = *termed;
    *termed |= signal == Signal::Term;
    signal == Signal::Kill && asked && ended()
}

fn root_ended(root: u32) -> bool {
    #[cfg(target_os = "macos")]
    if let Some(ended) = crate::macos::processes::ended(root) {
        return ended;
    }
    read_process_table().is_some_and(|rows| matches!(RootState::of(&rows, root), RootState::Ended))
}

fn in_grace(grace: Option<Instant>, (now, kill): (Instant, bool)) -> bool {
    !kill && grace.is_some_and(|end| now < end)
}

fn signal_tree(
    tree: Vec<u32>,
    grace: Option<Instant>,
    mut snapshot: impl FnMut() -> Vec<u32>,
    mut signal_each: impl FnMut(&[u32], Signal),
    mut alive: impl FnMut(&[u32]) -> bool,
    clock: impl Fn() -> (Instant, bool),
    mut nap: impl FnMut(Instant),
) {
    let open = || in_grace(grace, clock());
    let mut targets = Vec::new();
    if let Some(deadline) = grace.filter(|_| open()) {
        term_rounds(
            tree,
            &mut snapshot,
            &mut |pids| {
                targets.extend_from_slice(pids);
                if !pids.is_empty() && open() {
                    signal_each(pids, Signal::Term);
                }
            },
            &mut |pids| open() && alive(pids),
            &mut || {
                if !open() {
                    return false;
                }
                nap(deadline);
                open()
            },
        );
    } else {
        targets = tree;
    }
    targets.extend(snapshot());
    targets.sort_unstable();
    targets.dedup();
    signal_each(&targets, Signal::Kill);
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

#[cfg(test)]
#[path = "stop_tree_tests.rs"]
mod tests;
