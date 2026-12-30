use cjin_rows::RunEvidence;
use std::path::Path;

pub(super) fn made_path(path: &Path, run: &RunEvidence) -> bool {
    !run.unresolved.contains(path) && (run.created.contains(path) || run.renamed.contains_key(path))
}
