use std::io::{self, Write};
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use crate::alive_line::alive_line;
use crate::copy_log_to_stderr::copy_log_to_stderr;
use crate::exit_outcome::exit_outcome;
use crate::failed_wait::failed_wait;
use crate::first_reached::first_reached;
use crate::hang_watch::HangWatch;
use crate::watched::Watched;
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
) -> Watched {
    let limit_at = spec.limit.map(|limit| start + limit);
    let program = spec.cmd.program.to_string_lossy();
    let mut watch = HangWatch::new(spec.hang_window);
    let mut last_cpu = None;
    let mut lens = (0, 0);
    let mut copied = 0u64;
    let mut copied_err = 0u64;
    let mut alive_at = Duration::ZERO;
    let (waited, cause) = loop {
        on_tick();
        if let Some(status) = child.try_wait().transpose() {
            break (Some(status), None);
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
        let told_at = crate::stop_requested_at().map(|at| at.saturating_duration_since(start));
        let due = crate::stop_due();
        if let Some(cause) = StopCause::now(spec, &mut watch, read_from..elapsed, output_len, tree_cpu, told_at, due) {
            break (None, Some(cause));
        }
        if spec.alive_every.is_some_and(|every| elapsed - alive_at >= every) {
            let _ = writeln!(io::stderr(), "{}", alive_line(&program, elapsed, output_len));
            alive_at = elapsed;
        }
        thread::sleep(spec.tick);
    };
    let observed = Instant::now();
    let stop_at = crate::stop_requested_at();
    let requested = stop_at.is_some_and(|at| at <= observed);
    let first = first_reached(limit_at, None, stop_at, observed).0 == Some(StopCause::OverLimit);
    let stopped = cause.or(first.then_some(StopCause::OverLimit));
    let seen = matches!(waited, Some(Ok(_))).then_some(observed);
    job.terminate();
    let status = waited.unwrap_or_else(|| child.wait());
    let met = Instant::now();
    if spec.pass_through {
        copy_log_to_stderr(&spec.log, copied);
        if let Some(path) = spec.stderr_log.as_deref() {
            copy_log_to_stderr(path, copied_err);
        }
    }
    let ended = crate::ended_by_jin::ended_by_jin(requested, first);
    if ended {
        crate::note_run_end();
    }
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), None, stopped, requested, met),
        Err(error) => failed_wait(stopped, requested, format!("could not wait for {program}: {error}"), met),
    };
    Watched { outcome, cpu: job.cpu().or(last_cpu), seen, ended_by_jin: ended }
}
