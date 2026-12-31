use std::io;
use std::process::Child;
use std::time::Instant;

use crate::outcome::Outcome;
use crate::run_spec::RunSpec;
use crate::watched::Watched;

pub(crate) fn not_started(spec: &RunSpec, child: &mut Child, error: &io::Error) -> Watched {
    let failed = Instant::now();
    let _ = child.kill();
    let _ = child.wait();
    let ended = crate::ended_by_jin::ended_by_jin(crate::stop_requested_at().is_some_and(|at| at <= failed), false);
    if ended {
        crate::note_run_end();
    }
    let program = spec.cmd.program.to_string_lossy();
    Watched {
        outcome: Outcome::CouldNotStart { reason: format!("could not start {program} in a job object: {error}") },
        cpu: None,
        seen: Some(failed),
        ended_by_jin: ended,
    }
}
