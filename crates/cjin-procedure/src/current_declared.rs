use crate::declared_levels::declared_levels;
use crate::{declared_level, Declared};
use cjin_repo::Repository;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn current_declared(
    repo: &dyn Repository, top: &Path, levels: &[String], states: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, Declared>, String> {
    let mut current = BTreeMap::new();
    let mut missing = BTreeMap::new();
    for (file, state) in states {
        let path = top.join(file);
        match (!crate::special_path::special_path(&path)).then(|| std::fs::read(path)) {
            Some(Ok(bytes)) => { current.insert(file.clone(), declared_level(&bytes, levels)); }
            _ => { missing.insert(file.clone(), state.clone()); }
        }
    }
    if !missing.is_empty() {
        current.extend(declared_levels(repo, top, levels, &missing)?);
    }
    Ok(current)
}
