use cjin_rows::{header_declaration, without_declaration};
use crate::split::split;
use std::collections::BTreeMap;

pub(crate) fn declaration_edits(
    repo: &dyn cjin_repo::Repository,
    top: &std::path::Path,
    runners: &[cjin_cases::RunnerConfig],
    edits: &[(String, String, String)],
) -> Result<BTreeMap<String, bool>, cjin_runner::RunFault> {
    let edits: Vec<(&String, &str, &str)> = edits.iter()
        .filter(|(file, _, _)| runners.iter().any(|runner| runner.lists(file)))
        .filter_map(|(file, before, now)| {
            let (old_id, old_mark) = split(before);
            let (new_id, new_mark) = split(now);
            (!old_id.is_empty() && !new_id.is_empty() && old_mark == new_mark && old_id != new_id).then_some((file, old_id, new_id))
        }).collect();
    if edits.is_empty() {
        return Ok(BTreeMap::new());
    }
    let mut on_disk: BTreeMap<&String, Vec<u8>> = BTreeMap::new();
    let mut ids: Vec<String> = Vec::new();
    for (file, old_id, new_id) in &edits {
        ids.push(old_id.to_string());
        match read_regular::read_regular(&top.join(file.as_str())) {
            read_regular::PathRead::Bytes { bytes, .. } => {
                on_disk.insert(file, bytes);
            }
            _ => ids.push(new_id.to_string()),
        }
    }
    let blobs = repo.blobs(top, &ids).map_err(|e| crate::git_read_error::git_read_error("4", e))?;
    Ok(edits.into_iter().filter_map(|(file, old_id, new_id)| {
        let new = on_disk.get(file).or_else(|| blobs.get(new_id))?;
        let old = blobs.get(old_id)?;
        if only_declaration(old, new, false) {
            Some((file.clone(), false))
        } else {
            only_declaration(old, new, true).then(|| (file.clone(), true))
        }
    }).collect())
}

fn only_declaration(old: &[u8], new: &[u8], relevel: bool) -> bool {
    let Some(at) = header_declaration(new) else {
        return relevel && header_declaration(old).is_some_and(|was| without_declaration(old, was) == new);
    };
    let stripped = without_declaration(new, at);
    if old == stripped.as_slice() {
        return true;
    }
    header_declaration(old).is_some_and(|was| {
        let same = old[was.0..was.1].split(|b| b.is_ascii_whitespace()).filter(|w| !w.is_empty())
            .eq(new[at.0..at.1].split(|b| b.is_ascii_whitespace()).filter(|w| !w.is_empty()));
        (relevel || same) && without_declaration(old, was) == stripped
    })
}

#[cfg(all(test, unix))]
#[path = "declaration_edits_tests.rs"]
mod declaration_edits_tests;
