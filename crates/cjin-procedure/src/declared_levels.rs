use crate::declared_level::declared_level;
use crate::split::split;
use crate::Declared;
use cjin_repo::Repository;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn declared_levels(
    repo: &dyn Repository, top: &Path, levels: &[String], states: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, Declared>, cjin_runner::RunFault> {
    let ids: Vec<String> = states.values().map(|state| split(state).0.to_string()).filter(|id| !id.is_empty()).collect();
    let blobs = repo.blobs(top, &ids).map_err(|e| crate::git_read_error::git_read_error("4", e))?;
    Ok(states.iter().map(|(file, state)| {
        let level = blobs.get(split(state).0).map_or(Declared::Undeclared, |bytes| declared_level(bytes, levels));
        (file.clone(), level)
    }).collect())
}
