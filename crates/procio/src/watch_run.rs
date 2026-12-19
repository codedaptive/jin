use std::os::unix::process::ExitStatusExt;
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use crate::exit_outcome::exit_outcome;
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
    leftovers: &mut Vec<u32>,
) -> (Outcome, Option<Duration>) {
    let program = spec.cmd.program.to_string_lossy();
    let root = child.id();
    let mut tick = Tick::new(spec.hang_window);
    let ended_after_stop;
    let (status, stopped) = loop {
        let read_from = start.elapsed();
        let rows = read_process_table();
        match rows.as_deref().map(|r| RootState::of(r, root)) {
            Some(RootState::Ended) => {
                ended_after_stop = crate::stop_requested();
                break (stop_tree(child, spec, rows.as_deref(), traced, leftovers, grace(&tick, spec)), None);
            }
            Some(RootState::Running) => {}
            _ => {
                #[cfg(target_os = "macos")]
                let ended = crate::macos::processes::ended(root);
                #[cfg(not(target_os = "macos"))]
                let ended = None;
                if ended == Some(true) {
                    ended_after_stop = crate::stop_requested();
                    break (stop_tree(child, spec, Some(&[]), traced, leftovers, grace(&tick, spec)), None);
                }
                if ended.is_none() {
                    if let Some(status) = child.try_wait().transpose() {
                        ended_after_stop = crate::stop_requested();
                        break (status, None);
                    }
                }
            }
        }
        let (cause, _) = tick.sample(spec, &program, root, rows, read_from, start);
        if let Some(cause) = cause {
            ended_after_stop = crate::stop_requested();
            break (stop_tree(child, spec, None, traced, &mut Vec::new(), grace(&tick, spec)), Some(cause));
        }
        thread::sleep(spec.tick);
    };
    let stopped = stopped.or(tick.told.sent().then_some(StopCause::Told));
    let cpu = tick.finish(spec);
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), status.signal(), stopped),
        Err(error) => Outcome::CouldNotStart { reason: format!("could not wait for {program}: {error}") },
    };
    if ended_after_stop {
        crate::note_run_end();
    }
    (outcome, cpu)
}

fn grace(tick: &Tick, spec: &RunSpec) -> Duration {
    if tick.told.sent() { Duration::ZERO } else { spec.kill_grace }
}
