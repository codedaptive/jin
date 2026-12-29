use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::measured::Measured;
use crate::run_clean_measured_with::run_clean_measured_with;
use crate::traced_run::TracedRun;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;
use crate::RunSpec;

pub(crate) fn untraced(spec: &RunSpec, clean: &crate::CleanRun, reason: Option<String>) -> Measured<TracedRun> {
    let started = Cell::new(false);
    let Measured { run: report, other_load } = run_clean_measured_with(spec, clean, &started);
    let unseen = if started.get() {
        vec![Unseen { program: PathBuf::from(&spec.cmd.program), why: UnseenWhy::TracerCannotStart(reason) }]
    } else {
        Vec::new()
    };
    Measured { run: TracedRun {
        #[cfg(target_os = "macos")]
        tool_copies: Default::default(),
        report, processes: Default::default(), read: BTreeSet::new(), kinds: Default::default(), unresolved: Default::default(), removed: Default::default(), renamed: Default::default(), unresolved_removed: Default::default(), unresolved_rename_from: Default::default(), unresolved_rename_to: Default::default(), unseen }, other_load }
}

#[cfg(test)]
#[path = "untraced_tests.rs"]
mod tests;
