use std::io;
use std::process::Child;
use std::time::{Duration, Instant};

use crate::outcome::Outcome;
use crate::run_spec::RunSpec;

pub(crate) fn not_started(
    spec: &RunSpec,
    child: &mut Child,
    error: &io::Error,
) -> (Outcome, Option<Duration>, Option<Instant>) {
    let failed = Instant::now();
    let _ = child.kill();
    let _ = child.wait();
    crate::note_run_end();
    let program = spec.cmd.program.to_string_lossy();
    (Outcome::CouldNotStart { reason: format!("could not start {program} in a job object: {error}") }, None, Some(failed))
}
