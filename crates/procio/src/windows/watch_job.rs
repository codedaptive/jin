use std::io::{self, Write};
use std::process::Child;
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
    let mut held = None;
    let poll = || {
        on_tick();
        child.try_wait().transpose()
    };
    let sample = || {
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
        let (cause, kill_due) = StopCause::unless_held(&mut held, spec, elapsed, told_at, due, || {
            StopCause::now(spec, &mut watch, read_from..elapsed, output_len, tree_cpu, told_at, due)
        });
        if !kill_due && spec.alive_every.is_some_and(|every| elapsed - alive_at >= every) {
            let _ = writeln!(io::stderr(), "{}", alive_line(&program, elapsed, output_len));
            alive_at = elapsed;
        }
        (cause, kill_due)
    };
    let (waited, cause, observed, stop_at) = watch_until_end(
        poll, sample, limit_at, Instant::now, crate::stop_requested_at, crate::stop_due,
        || StopCause::nap(spec.tick, limit_at, crate::stop_due),
    );
    job.terminate();
    let requested = stop_at.is_some_and(|at| at <= observed);
    let (limit, ended) = first_reached(limit_at, None, stop_at, observed);
    let stopped = cause.or(limit);
    let seen = matches!(waited, Some(Ok(_))).then_some(observed);
    let status = waited.unwrap_or_else(|| child.wait());
    let met = Instant::now();
    if spec.pass_through {
        copy_log_to_stderr(&spec.log, copied);
        if let Some(path) = spec.stderr_log.as_deref() {
            copy_log_to_stderr(path, copied_err);
        }
    }
    if ended {
        crate::note_run_end();
    }
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), None, stopped, requested, met),
        Err(error) => failed_wait(stopped, requested, format!("could not wait for {program}: {error}"), met),
    };
    Watched { outcome, cpu: job.cpu().or(last_cpu), seen, ended_by_jin: ended }
}

fn watch_until_end<T>(
    mut poll: impl FnMut() -> Option<T>,
    mut sample: impl FnMut() -> (Option<StopCause>, bool),
    limit_at: Option<Instant>,
    now: impl Fn() -> Instant,
    stop_requested_at: impl FnOnce() -> Option<Instant>,
    stop_due: impl Fn() -> bool,
    mut nap: impl FnMut(),
) -> (Option<T>, Option<StopCause>, Instant, Option<Instant>) {
    let (waited, cause) = loop {
        if let Some(status) = poll() {
            break (Some(status), None);
        }
        let (cause, kill_due) = sample();
        if kill_due {
            break (None, cause);
        }
        nap();
    };
    let observed = now();
    let stop_at = stop_requested_at();
    if waited.is_some() && stop_at.is_some_and(|at| at <= observed) {
        while !stop_due() && limit_at.is_none_or(|limit| now() < limit) {
            nap();
        }
    }
    let stop_won = first_reached(limit_at, None, stop_at, observed).1;
    (waited, cause.or(stop_won.then_some(StopCause::Told)), observed, stop_at)
}

#[cfg(test)]
#[path = "watch_job_tests.rs"]
mod tests;
