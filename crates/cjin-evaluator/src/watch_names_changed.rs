use crate::explain::explain;
use cjin_rows::RunEvidence;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub fn watch_names_changed(
    spellings: &[PathBuf],
    evidence: &RunEvidence,
    listed: &str,
    observed: &str,
    without: impl FnOnce(&BTreeSet<PathBuf>) -> String,
) -> bool {
    !explain(&[spellings.to_vec()], Some(evidence), listed, observed, without)
}
