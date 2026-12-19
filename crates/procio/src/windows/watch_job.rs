use std::io::{self, Write};
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use crate::alive_line::alive_line;
use crate::copy_log_to_stderr::copy_log_to_stderr;
use crate::exit_outcome::exit_outcome;
use crate::hang_watch::HangWatch;
use crate::outcome::Outcome;
use crate::output_len::output_len;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;
use crate::windows::job::Job;

pub(crate) fn watch_job(
    spec: &RunSpec,
    child: &mut Child,
    job: &Job,
    start: Instant,
    on_tick: &mut dyn FnMut(),
    leftovers: &mut Vec<u32>,
) -> (Outcome, Option<Duration>) {
    let program = spec.cmd.program.to_string_lossy();
    let mut watch = HangWatch::new(spec.hang_window);
    let mut last_cpu = None;
    let mut lens = (0, 0);
    let mut copied = 0u64;
    let mut copied_err = 0u64;
    let mut alive_at = Duration::ZERO;
    let ended_after_stop;
    let (status, stopped) = loop {
        on_tick();
        if let Some(status) = child.try_wait().transpose() {
            ended_after_stop = crate::stop_requested();
            leftovers.extend(job.processes().into_iter().filter(|&pid| pid != child.id()));
            job.terminate();
            break (status, None);
        }
        let read_from = start.elapsed();
        let tree_cpu = job.cpu();
        let elapsed = start.elapsed();
        last_cpu = tree_cpu.or(last_cpu);
        let output_len = output_len(spec, &mut lens);
        if spec.pass_through {
            copied = copy_log_to_stderr(&spec.log, copied);
            copied_err = spec.stderr_log.as_deref().map_or(0, |path| copy_log_to_stderr(path, copied_err));
        }
        if let Some(cause) = StopCause::now(spec, &mut watch, read_from..elapsed, output_len, tree_cpu, crate::stop_due()) {
            ended_after_stop = crate::stop_requested();
            job.terminate();
            break (child.wait(), Some(cause));
        }
        if spec.alive_every.is_some_and(|every| elapsed - alive_at >= every) {
            let _ = writeln!(io::stderr(), "{}", alive_line(&program, elapsed, output_len));
            alive_at = elapsed;
        }
        thread::sleep(spec.tick);
    };
    if spec.pass_through {
        copy_log_to_stderr(&spec.log, copied);
        if let Some(path) = spec.stderr_log.as_deref() {
            copy_log_to_stderr(path, copied_err);
        }
    }
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), None, stopped),
        Err(error) => Outcome::CouldNotStart { reason: format!("could not wait for {program}: {error}") },
    };
    if ended_after_stop {
        crate::note_run_end();
    }
    (outcome, job.cpu().or(last_cpu))
}
