use cjin_rows::RunEvidence;
use std::collections::BTreeSet;
use std::path::PathBuf;

pub(super) fn explain(
    moved: &[Vec<PathBuf>],
    evidence: Option<&RunEvidence>,
    listed: &str,
    end: &str,
    end_without: impl FnOnce(&BTreeSet<PathBuf>) -> String,
) -> bool {
    if end == listed {
        return true;
    }
    let Some(evidence) = evidence else { return false };
    let mut own = BTreeSet::new();
    for spellings in moved {
        let names = own_names(spellings, evidence);
        if names.is_empty() {
            return false;
        }
        own.extend(names);
    }
    !moved.is_empty() && end_without(&own) == listed
}

fn own_names(spellings: &[PathBuf], evidence: &RunEvidence) -> Vec<PathBuf> {
    let Some(folder) = spellings.first() else { return Vec::new() };
    evidence
        .created
        .iter()
        .chain(&evidence.removed)
        .chain(evidence.renamed.keys())
        .chain(evidence.renamed.values())
        .filter(|path| path.parent().is_some_and(|parent| spellings.iter().any(|spelling| spelling == parent)))
        .filter(|path| !evidence.unresolved.contains(*path))
        .filter_map(|path| path.file_name().map(|name| folder.join(name)))
        .collect()
}

#[cfg(test)]
#[path = "explain_tests.rs"]
mod tests;
