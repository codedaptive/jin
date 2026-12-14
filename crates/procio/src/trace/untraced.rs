use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::clean_run::CleanRun;
use crate::measured::Measured;
use crate::run_clean_measured::run_clean_measured;
use crate::traced_run::TracedRun;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;
use crate::RunSpec;

pub(crate) fn untraced(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    let Measured { run: report, other_load } = run_clean_measured(spec, clean);
    let unseen = vec![Unseen { program: PathBuf::from(&spec.cmd.program), why: UnseenWhy::TracerCannotStart }];
    Measured { run: TracedRun {
        #[cfg(target_os = "macos")]
        tool_copies: Default::default(),
        report, processes: Default::default(), read: BTreeSet::new(), kinds: Default::default(), leftovers: vec![], unseen }, other_load }
}
