use std::os::unix::process::ExitStatusExt;
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use crate::exit_outcome::exit_outcome;
use crate::failed_wait::failed_wait;
use crate::outcome::Outcome;
use crate::read_process_table::read_process_table;
use crate::root_state::RootState;
use crate::run_spec::RunSpec;
use crate::stop_tree::stop_tree;
use crate::tick::Tick;

pub(crate) fn watch_run(
    spec: &RunSpec,
    child: &mut Child,
    start: Instant,
    traced: &dyn Fn() -> Vec<u32>,
) -> (Outcome, Option<Duration>, Option<Instant>) {
    let program = spec.cmd.program.to_string_lossy();
    let root = child.id();
    let mut tick = Tick::new(spec.hang_window);
    let requested;
    let (status, stopped, seen) = loop {
        let read_from = start.elapsed();
        let rows = read_process_table();
        match rows.as_deref().map(|r| RootState::of(r, root)) {
            Some(RootState::Ended) => {
                let seen = Instant::now();
                requested = crate::stop_requested();
                break (stop_tree(child, spec, rows.as_deref(), traced), None, Some(seen));
            }
            Some(RootState::Running) => {}
            _ => {
                #[cfg(target_os = "macos")]
                let ended = crate::macos::processes::ended(root);
                #[cfg(not(target_os = "macos"))]
                let ended = None;
                if ended == Some(true) {
                    let seen = Instant::now();
                    requested = crate::stop_requested();
                    break (stop_tree(child, spec, Some(&[]), traced), None, Some(seen));
                }
                if ended.is_none() {
                    if let Some(status) = child.try_wait().transpose() {
                        let seen = status.is_ok().then(Instant::now);
                        requested = crate::stop_requested();
                        break (status, None, seen);
                    }
                }
            }
        }
        let (cause, _) = tick.sample(spec, &program, root, rows, read_from, start);
        if let Some(cause) = cause {
            requested = crate::stop_requested();
            break (stop_tree(child, spec, None, traced), Some(cause), None);
        }
        thread::sleep(spec.tick);
    };
    let met = Instant::now();
    let cpu = tick.finish(spec);
    if crate::ended_by_jin::ended_by_jin(stopped.is_some(), status.is_ok(), requested) {
        crate::note_run_end();
    }
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), status.signal(), stopped, requested, met),
        Err(error) => failed_wait(stopped, requested, format!("could not wait for {program}: {error}"), met),
    };
    (outcome, cpu, seen)
}
