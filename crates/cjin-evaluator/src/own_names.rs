use cjin_rows::RunEvidence;
use std::path::PathBuf;

pub(super) fn own_names(run: &RunEvidence) -> impl Iterator<Item = &PathBuf> {
    run.created.iter()
        .chain(&run.removed)
        .chain(run.renamed.keys())
        .chain(run.renamed.values())
        .filter(move |path| !run.unresolved.contains(*path))
}
