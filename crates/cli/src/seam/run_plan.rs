//! RunPlan: what one run of a check under the folder's lock needs beyond the store and the key.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.
use checks::{Check, CheckFile};
use receipts::{Narrowing, RunScope};
use runners::CoveredCode;
use std::path::Path;

/// The check, the check files it was read from, the repository's top, the covered code its key was made from and
/// its package cover's paths, the narrowing its answer was asked under, and how it is to run.
pub(super) struct RunPlan<'a> {
    pub check: &'a Check,
    /// The check files the check was read from, which carry a measure's numbers into its definition hash.
    pub files: &'a [CheckFile],
    pub top: &'a Path,
    pub covered: CoveredCode,
    /// The package cover's paths worked out from the manifests before the run; None for any other cover. The
    /// receipt's `code.files` is taken over them.
    pub package: Option<Vec<String>>,
    /// The tests to run by name (`--failed`), as the receipt holds them; empty runs the whole check.
    pub names: Vec<String>,
    pub scope: RunScope,
    pub sealed: bool,
    /// The hash of the test list of the check's latest whole-run receipt, when it has one.
    pub last_list: Option<String>,
    /// The ids of the disputed receipts this run settles, which its receipt names in `settles` and `replaces`; empty
    /// for any other run.
    pub settles: Vec<String>,
    /// `--live`: the run's output also passes through on stderr.
    pub live: bool,
    /// The narrowing the check's answer was asked under (`run_narrowing`); a caller waiting on another run is
    /// answered by that run's receipt only under it.
    pub narrowing: &'a Narrowing,
}
