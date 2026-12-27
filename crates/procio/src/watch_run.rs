use std::os::unix::process::ExitStatusExt;
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use crate::exit_outcome::exit_outcome;
use crate::failed_wait::failed_wait;
use crate::limit_first::limit_first;
use crate::outcome::Outcome;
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
) -> (Outcome, Option<Duration>, Option<Instant>) {
    let limit_at = spec.limit.map(|limit| start + limit);
    let program = spec.cmd.program.to_string_lossy();
    let root = child.id();
    let mut tick = Tick::new(spec.hang_window);
    let (waited, cause, initial) = loop {
        let read_from = start.elapsed();
        let rows = read_process_table();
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
        let (cause, _) = tick.sample(spec, &program, root, rows, read_from, start);
        if cause.is_some() {
            break (None, cause, None);
        }
        thread::sleep(spec.tick);
    };
    let observed = Instant::now();
    let stop_at = crate::stop_requested_at();
    let requested = stop_at.is_some_and(|at| at <= observed);
    let first = limit_first(limit_at, stop_at, observed);
    let stopped = cause.or(first.then_some(StopCause::OverLimit));
    let seen = waited.as_ref().map_or(initial.is_some(), Result::is_ok).then_some(observed);
    let status = match waited {
        Some(status) => {
            if first {
                let _ = stop_tree(child, spec, initial.as_deref(), traced, status.is_ok());
            }
            status
        }
        None => stop_tree(child, spec, initial.as_deref(), traced, false),
    };
    let met = Instant::now();
    let cpu = tick.finish(spec);
    if crate::ended_by_jin::ended_by_jin(requested, first) {
        crate::note_run_end();
    }
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), status.signal(), stopped, requested, met),
        Err(error) => failed_wait(stopped, requested, format!("could not wait for {program}: {error}"), met),
    };
    (outcome, cpu, seen)
}
