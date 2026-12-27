use std::collections::{HashMap, hash_map::Entry};
use std::os::unix::process::ExitStatusExt;
use std::process::Child;
use std::thread;
use std::time::Instant;

use crate::exit_outcome::exit_outcome;
use crate::failed_wait::failed_wait;
use crate::first_reached::first_reached;
use crate::watched::Watched;
use crate::read_process_table::read_process_table;
use crate::root_state::RootState;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;
use crate::stop_tree::stop_tree;
use crate::tick::Tick;

pub(crate) fn watch_run(
    spec: &RunSpec,
    child: &mut Child,
    start: Instant,
    traced: &dyn Fn() -> Vec<u32>,
) -> Watched {
    let limit_at = spec.limit.map(|limit| start + limit);
    let program = spec.cmd.program.to_string_lossy();
    let mut tick = Tick::new(spec.hang_window);
    let mut starts = HashMap::new();
    let (waited, cause, initial) = monitor(spec, child, start, &program, &mut tick, &mut starts);
    let observed = Instant::now();
    let stop_at = crate::stop_requested_at();
    let requested = stop_at.is_some_and(|at| at <= observed);
    let first = first_reached(limit_at, None, stop_at, observed).0 == Some(StopCause::OverLimit);
    let stopped = cause.or(first.then_some(StopCause::OverLimit));
    let seen = waited.as_ref().map_or(initial.is_some(), Result::is_ok).then_some(observed);
    let status = match waited {
        Some(status) => {
            if first || requested {
                let _ = stop_tree(child, spec, initial.as_deref(), traced, status.is_ok(), &mut starts);
            }
            status
        }
        None => stop_tree(child, spec, initial.as_deref(), traced, false, &mut starts),
    };
    let met = Instant::now();
    let cpu = tick.finish(spec);
    let ended = crate::ended_by_jin::ended_by_jin(requested, first);
    if ended {
        crate::note_run_end();
    }
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), status.signal(), stopped, requested, met),
        Err(error) => failed_wait(stopped, requested, format!("could not wait for {program}: {error}"), met),
    };
    Watched { outcome, cpu, seen, ended_by_jin: ended }
}

type Observation = (
    Option<std::io::Result<std::process::ExitStatus>>,
    Option<StopCause>,
    Option<Vec<crate::process_row::ProcessRow>>,
);

fn monitor(
    spec: &RunSpec,
    child: &mut Child,
    start: Instant,
    program: &str,
    tick: &mut Tick,
    starts: &mut HashMap<u32, u128>,
) -> Observation {
    let root = child.id();
    loop {
        let read_from = start.elapsed();
        let rows = read_process_table();
        record_starts(rows.as_deref().unwrap_or_default(), root, starts);
        match rows.as_deref().map(|r| RootState::of(r, root)) {
            Some(RootState::Ended) => break (None, None, rows),
            Some(RootState::Running) => {}
            _ => {
                #[cfg(target_os = "macos")]
                let ended = crate::macos::processes::ended(root);
                #[cfg(not(target_os = "macos"))]
                let ended = None;
                if ended == Some(true) {
                    break (None, None, Some(Vec::new()));
                }
                if ended.is_none() {
                    if let Some(status) = child.try_wait().transpose() {
                        break (Some(status), None, rows);
                    }
                }
            }
        }
        let (cause, _) = tick.sample(spec, program, root, rows, read_from, start);
        if cause.is_some() {
            break (None, cause, None);
        }
        thread::sleep(spec.tick);
    }
}

fn record_starts(rows: &[crate::process_row::ProcessRow], root: u32, starts: &mut HashMap<u32, u128>) {
    for pid in crate::tree_of::tree_of(rows, root) {
        let Entry::Vacant(entry) = starts.entry(pid) else { continue };
        if let Some(start) = crate::process_start_at::process_start_at(pid) {
            entry.insert(start);
        }
    }
}
