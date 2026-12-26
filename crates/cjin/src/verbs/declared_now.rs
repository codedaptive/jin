use cjin_procedure::{declared_level, Declared};
use cjin_repo::Repository as _;
use cjin_repo_git::Git;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) fn declared_now(
    top: &Path,
    files: &BTreeSet<String>,
    levels: &[String],
) -> Result<BTreeMap<String, Declared>, RunFault> {
    let mut current = BTreeMap::new();
    let mut missing = Vec::new();
    for file in files {
        match std::fs::read(top.join(file)) {
            Ok(bytes) => { current.insert(file.clone(), declared_level(&bytes, levels)); }
            Err(_) => missing.push(file),
        }
    }
    if missing.is_empty() {
        return Ok(current);
    }
    let states = Git.file_states(top).map_err(cjin_procedure::git_fault)?;
    let by_file: Vec<_> = missing.into_iter().map(|file| {
        let state = states.0.get(file).map_or("", String::as_str);
        let end = state.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(state.len());
        (file, &state[..end])
    }).collect();
    let ids: Vec<_> = by_file.iter().filter(|(_, id)| !id.is_empty()).map(|(_, id)| id.to_string()).collect();
    let blobs = Git.blobs(top, &ids).map_err(cjin_procedure::git_fault)?;
    for (file, id) in by_file {
        current.insert(file.clone(), blobs.get(id).map_or(Declared::Undeclared, |bytes| declared_level(bytes, levels)));
    }
    Ok(current)
}
