//! RunPlan: what one run of a check under the folder's lock needs beyond the store and the key.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.
use checks::Check;
use receipts::RunScope;
use runners::CoveredCode;
use std::path::Path;

/// The check, the repository's top, the covered code its key was made from, and how it is to run.
pub(super) struct RunPlan<'a> {
    pub check: &'a Check,
    pub top: &'a Path,
    pub covered: CoveredCode,
    /// The tests to run by name (`--failed`), as the receipt holds them; empty runs the whole check.
    pub names: Vec<String>,
    pub scope: RunScope,
    pub sealed: bool,
    /// The hash of the test list of the check's latest whole-run receipt, when it has one.
    pub last_list: Option<String>,
}
