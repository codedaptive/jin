//! `watch_run`: watch a started run until it ends or Jin stops it, then stop what it left running.
//!
//! No sibling unit tests: it waits on and signals a real process, which a unit test may not. Its decisions
//! (`HangWatch`, `StopCause::now`, `RootState`, `exit_outcome`, `alive_line`) have their own. Its tick is `Tick`'s
//! (`sample`, `alive`, `finish`), shared with Linux's `watch_traced`; `Tick` has no unit tests of its own, since it
//! reads the process table's rows, the clock and the log files and writes stderr. Both are proved by the integration
//! tests in `tests/run_logged.rs`.

use std::os::unix::process::ExitStatusExt;
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use crate::exit_outcome::exit_outcome;
use crate::outcome::Outcome;
use crate::read_process_table::read_process_table;
use crate::root_state::RootState;
use crate::run_spec::RunSpec;
use crate::stop_tree::stop_tree;
use crate::tick::Tick;

/// Sample the run until the root ends or the deadline or hang watch stops it.
/// Keep the root unreaped while cleaning up. Only children surviving a natural
/// end are leftovers. A timeout still has its own outcome.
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
    let (status, stopped) = loop {
        let read_from = start.elapsed();
        let rows = read_process_table();
        match rows.as_deref().map(|r| RootState::of(r, root)) {
            Some(RootState::Ended) => {
                break (stop_tree(child, spec, rows.as_deref(), traced, leftovers), None);
            }
            Some(RootState::Running) => {}
            _ => {
                #[cfg(target_os = "macos")]
                let ended = crate::macos::processes::ended(root);
                #[cfg(not(target_os = "macos"))]
                let ended = None;
                if ended == Some(true) {
                    break (stop_tree(child, spec, Some(&[]), traced, leftovers), None);
                }
                // Once reaped by try_wait the pid is unsafe to signal.
                if ended.is_none() {
                    if let Some(status) = child.try_wait().transpose() {
                        break (status, None);
                    }
                }
            }
        }
        let (cause, _) = tick.sample(spec, &program, root, rows, read_from, start);
        if let Some(cause) = cause {
            break (stop_tree(child, spec, None, traced, &mut Vec::new()), Some(cause));
        }
        thread::sleep(spec.tick);
    };
    let cpu = tick.finish(spec);
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), status.signal(), stopped),
        Err(error) => Outcome::CouldNotStart { reason: format!("could not wait for {program}: {error}") },
    };
    (outcome, cpu)
}
