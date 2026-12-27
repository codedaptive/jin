use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::measured::Measured;
use crate::outcome::Outcome;
use crate::traced_run::TracedRun;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;
use crate::RunSpec;

pub(crate) fn untraced(spec: &RunSpec, clean: &crate::CleanRun, reason: Option<String>) -> Measured<TracedRun> {
    let Measured { run: report, other_load } = crate::run_clean_measured::run_clean_measured(spec, clean);
    let unseen = if report.no_temp_folder.is_none() && !matches!(report.outcome, Outcome::NotLaunched) {
        vec![Unseen { program: PathBuf::from(&spec.cmd.program), why: UnseenWhy::TracerCannotStart(reason) }]
    } else {
        Vec::new()
    };
    Measured { run: TracedRun {
        #[cfg(target_os = "macos")]
        tool_copies: Default::default(),
        report, processes: Default::default(), read: BTreeSet::new(), kinds: Default::default(), unseen }, other_load }
}
