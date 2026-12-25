//! `watch_run` on Windows: put a started run in a job object, then watch it there until it ends or Jin stops it
//! (`watch_job`), ending what it left running by terminating the job.
//!
//! No sibling unit tests: it runs and stops a real process tree, which a unit test may not. Its decisions
//! (`HangWatch`, `StopCause::now`, `exit_outcome`, `alive_line`, `job_cpu_time`) have their own; it is proved on
//! Windows by the integration tests in `tests/run_logged.rs`, `tests/run_clean_*.rs` and
//! `tests/run_logged_windows.rs`.

use std::process::Child;
use std::time::{Duration, Instant};

use crate::outcome::Outcome;
use crate::run_spec::RunSpec;
use crate::windows::job::Job;
use crate::windows::not_started::not_started;
use crate::windows::watch_job::watch_job;

pub(crate) fn watch_run(spec: &RunSpec, child: &mut Child, start: Instant) -> (Outcome, Option<Duration>, Option<Instant>) {
    let job = match Job::start(child) {
        Ok(job) => job,
        Err(error) => return not_started(spec, child, &error),
    };
    watch_job(spec, child, &job, start, &mut || {})
}
