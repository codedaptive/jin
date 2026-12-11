//! RunPlan: what one run of a check under its run locks needs beyond the store and the key.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.
use checks::{Check, CheckIndex};
use receipts::{Narrowing, RunScope};
use runners::CoveredCode;
use std::path::Path;

/// The check, the index of the check files it was read from, the repository's top, the covered code its key was made
/// from and its package cover's paths, the narrowing its answer was asked under, and how it is to run. The index has
/// a lifetime of its own (`'f`, its files'): `CheckIndex` is invariant in it, so one index serves every check of a
/// run while each plan borrows it only as long as the plan lives.
pub(super) struct RunPlan<'a, 'f> {
    pub check: &'a Check,
    /// The index of the check files the check was read from, which carry a measure's numbers into its definition hash.
    pub index: &'a CheckIndex<'f>,
    pub top: &'a Path,
    pub covered: CoveredCode,
    /// The package cover's paths worked out from the manifests before the run; None for any other cover. The
    /// receipt's `code.files` is taken over them.
    pub package: Option<Vec<String>>,
    /// The tests to run by name (`--failed`), as the receipt holds them; empty runs the whole check.
    pub names: Vec<String>,
    pub scope: RunScope,
    pub sealed: bool,
    /// The hash of the test list of the latest whole-run receipt of the check's definition on this platform, a
    /// `not available` one passed over, when it has one.
    pub last_list: Option<String>,
    /// The ids of the disputed receipts this run settles, which its receipt names in `settles` and `replaces`; empty
    /// for any other run.
    pub settles: Vec<String>,
    /// `--live`: the run's output also passes through on stderr.
    pub live: bool,
    /// The narrowing the answer was asked under, its outside state replaced by a read made before the run takes its
    /// locks (`run_one`), used for the wait and the plan; the receipt records the read made under them (`run_locked`).
    pub narrowing: &'a Narrowing,
}
