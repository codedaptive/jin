use super::{in_walk, JudgeInputs};
use crate::{
    changed_since::spellings, folder_hash::folder_hash, has_tracked::has_tracked,
    made_path::made_path, outside_names::outside_names,
    watch::watch_names_changed, Evaluator,
};
use cjin_rows::{GitListing, Row, RunEvidence, ABSENT, LIST, OUT, UNREADABLE};
use cjin_tree::stored_list_digest;
use read_regular::{shape, PathShape};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(super) fn table_folder_changed(
    inputs: &JudgeInputs<'_>,
    folder: &Path,
    snapshot: &Result<BTreeSet<String>, String>,
    row: &Row,
    run: &RunEvidence,
) -> bool {
    let Ok(observed) = snapshot else { return true };
    if row.kind == LIST {
        return listing_changed(inputs, folder, observed, row, run);
    }
    if row.kind == OUT && folder_hash(&row.hash) {
        return outside_changed(folder, observed, row, run);
    }
    let path = inputs.top.join(&row.name);
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else { return true };
    if row.hash == ABSENT {
        return observed.contains(name) && !made_path(&path, run);
    }
    !observed.contains(name) || row.hash.starts_with(UNREADABLE)
        || Evaluator::new(&inputs.top).machine(row) != row.hash
}

fn listing_changed(
    inputs: &JudgeInputs<'_>, folder: &Path, observed: &BTreeSet<String>, row: &Row, run: &RunEvidence,
) -> bool {
    let (listed, excluded) = row.hash.split_once('/').unwrap_or((&row.hash, ""));
    let names = match inputs.git.names(folder) {
        Err(_) => return true,
        Ok(GitListing::Absent) => None,
        Ok(GitListing::Names(visible)) => Some(observed.iter().filter(|name| {
            let path = folder.join(name);
            if !visible.contains(*name) && shape(&path) != PathShape::Absent {
                return false;
            }
            let rel = crate::child_rel::child_rel(&row.name, name);
            in_walk(inputs, &path) && (!excluded.split('/').any(|output| output == name.as_str())
                || has_tracked(&rel, inputs.tracked))
        }).collect::<Vec<_>>()),
    };
    let digest = |own: &BTreeSet<PathBuf>| {
        let kept = names.as_ref().map(|names| names.iter()
            .filter(|name| !own.contains(&folder.join(name))).map(|name| name.as_str()));
        stored_list_digest(&row.name, true, kept)
    };
    watch_names_changed(&spellings(folder.into()), run, listed, &digest(&BTreeSet::new()), digest)
}

fn outside_changed(folder: &Path, observed: &BTreeSet<String>, row: &Row, run: &RunEvidence) -> bool {
    let root = Path::new(&row.name);
    let digest = |own: &BTreeSet<PathBuf>| {
        if observed.iter().map(|name| folder.join(name))
            .any(|path| !own.contains(&path) && shape(&path) == PathShape::Absent)
        {
            return UNREADABLE.to_owned();
        }
        outside_names(root, &|rel| {
            let path = root.join(rel);
            own.contains(&path) || (path.parent() == Some(folder)
                && path.file_name().and_then(|s| s.to_str()).is_none_or(|name| !observed.contains(name)))
        }).0
    };
    row.hash.starts_with(UNREADABLE)
        || watch_names_changed(&spellings(folder.into()), run, &row.hash, &digest(&BTreeSet::new()), digest)
}
