//! `untraced`: a run the tracer cannot watch.
//!
//! No sibling unit tests: it starts a real program, which a unit test may not.

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::clean_run::CleanRun;
use crate::run_clean::run_clean;
use crate::traced_run::TracedRun;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;
use crate::RunSpec;

/// Runs `spec` unwatched, so the run's verdict is still shown, and names its program as `TracerCannotStart`: `read`
/// is empty because nothing was watched, not because nothing was read. Not a `CouldNotStart` outcome, which would
/// say the program itself could not start.
pub(crate) fn untraced(spec: &RunSpec, clean: &CleanRun) -> TracedRun {
    TracedRun {
        report: run_clean(spec, clean),
        read: BTreeSet::new(),
        unseen: vec![Unseen { program: PathBuf::from(&spec.cmd.program), why: UnseenWhy::TracerCannotStart }],
    }
}
