use super::{
    change_time::change_time,
    changed_since::spellings,
    child_rel::child_rel,
    explain::explain,
    folder_entries::folder_entries,
    kept_since::kept_since,
    list_state::list_state,
    outside_names::outside_names,
    Evaluator,
};
use cjin_rows::{Row, RowSource, RunEvidence, OUT, UNREADABLE};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn dated(path: &Path) -> Option<SystemTime> {
    change_time(path).or_else(|| std::fs::metadata(path).ok()?.modified().ok())
}

fn moved_during(path: &Path, started: SystemTime) -> bool {
    kept_since(dated(path), started)
}

pub(super) fn names_changed(evaluator: &Evaluator, r: &Row, path: &Path, started: SystemTime, evidence: Option<&RunEvidence>) -> bool {
    let outside = r.kind == OUT;
    let end = if outside { evaluator.outside_walk(path).0 } else { evaluator.hashed_now(r) };
    let was = r.hash.starts_with(UNREADABLE);
    let is = end.starts_with(UNREADABLE);
    if was != is || (path.is_dir() && (is || dated(path).is_none())) {
        return true;
    }
    let folders = if outside { outside_folders(evaluator, path) } else { vec![path.to_path_buf()] };
    let moved: Vec<_> = folders.into_iter().filter(|folder| moved_during(folder, started)).map(spellings).collect();
    if was {
        return !moved.is_empty();
    }
    (!moved.is_empty() || end != r.hash)
        && !explain(&moved, evidence, &r.hash, &end, |own| {
            if outside { outside_without(evaluator, path, own) } else { listed_without(evaluator, r, own) }
        })
}

fn outside_folders(evaluator: &Evaluator, dir: &Path) -> Vec<PathBuf> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![dir.to_path_buf()];
    let mut folders = Vec::new();
    while let Some(folder) = pending.pop() {
        if evaluator.private(&folder) || !seen.insert(folder.canonicalize().unwrap_or_else(|_| folder.clone())) {
            continue;
        }
        if let Ok(entries) = folder_entries(&folder) {
            pending.extend(entries.filter_map(Result::ok).map(|name| folder.join(name)).filter(|child| child.is_dir()));
        }
        folders.push(folder);
    }
    folders
}

fn outside_without(evaluator: &Evaluator, dir: &Path, own: &BTreeSet<PathBuf>) -> String {
    let left_out: BTreeSet<_> = own
        .iter()
        .filter_map(|path| path.strip_prefix(dir).ok())
        .map(|rel| rel.to_string_lossy().replace('\\', "/"))
        .collect();
    outside_names(dir, &|rel| left_out.contains(rel) || evaluator.private(&dir.join(rel))).0
}

fn listed_without(evaluator: &Evaluator, r: &Row, own: &BTreeSet<PathBuf>) -> String {
    let names: BTreeSet<_> = own.iter().filter_map(|path| path.file_name()?.to_str()).collect();
    if let Some((_, excluded)) = r.hash.split_once('/') {
        let more: Vec<_> = std::iter::once(excluded).chain(names.iter().copied()).collect();
        let without = evaluator.filtered_listing(&r.name, &more.join("/"));
        let digest = without.split('/').next().unwrap_or_default();
        return format!("{digest}/{excluded}");
    }
    if evaluator.visible.is_some() && evaluator.commit.is_none() {
        return evaluator.listing_digest(&r.name, &names);
    }
    let omitted: BTreeSet<_> = names.iter().map(|name| child_rel(&r.name, name)).collect();
    let passes = |rel: &str, folder: bool| omitted.contains(rel) || evaluator.passes_over(rel, folder);
    match &evaluator.commit {
        Some(tree) => tree.list(&r.name, passes),
        None => list_state(&evaluator.top.join(&r.name), |name, folder| passes(&child_rel(&r.name, name), folder)),
    }
}

#[cfg(test)]
#[path = "names_changed_tests.rs"]
mod names_changed_tests;
