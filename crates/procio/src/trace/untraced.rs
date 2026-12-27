use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::measured::Measured;
use crate::traced_run::TracedRun;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;
use crate::RunSpec;

#[cfg(not(target_os = "macos"))]
pub(crate) fn untraced(spec: &RunSpec, clean: &crate::CleanRun) -> Measured<TracedRun> {
    unavailable(spec, crate::run_clean_measured::run_clean_measured(spec, clean))
}

#[cfg(target_os = "macos")]
pub(crate) fn failed(spec: &RunSpec, error: std::io::Error) -> Measured<TracedRun> {
    let start_failed = Some(std::time::Instant::now());
    let reason = format!("could not prepare the trace folder: {error}");
    let run = crate::RunReport {
        outcome: crate::Outcome::CouldNotStart { reason }, wall: Default::default(), cpu: None, seen: None, start_failed,
        ended_by_jin: false, tracer_fault: None,
    };
    unavailable(spec, Measured { run, other_load: None })
}

fn unavailable(spec: &RunSpec, Measured { run: report, other_load }: Measured<crate::RunReport>) -> Measured<TracedRun> {
    let unseen = vec![Unseen { program: PathBuf::from(&spec.cmd.program), why: UnseenWhy::TracerCannotStart }];
    Measured { run: TracedRun {
        #[cfg(target_os = "macos")]
        tool_copies: Default::default(),
        report, processes: Default::default(), read: BTreeSet::new(), kinds: Default::default(), unseen }, other_load }
}
