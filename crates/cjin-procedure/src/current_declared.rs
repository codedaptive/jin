use crate::declared_levels::declared_levels;
use crate::{declared_level, Declared};
use cjin_repo::Repository;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn current_declared(
    repo: &dyn Repository, top: &Path, levels: &[String], states: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, Declared>, cjin_runner::RunFault> {
    let mut current = BTreeMap::new();
    let mut missing = BTreeMap::new();
    for (file, state) in states {
        match read_regular::read_regular(&top.join(file)) {
            read_regular::PathRead::Bytes { bytes, .. } => { current.insert(file.clone(), declared_level(&bytes, levels)); }
            _ => { missing.insert(file.clone(), state.clone()); }
        }
    }
    if !missing.is_empty() {
        current.extend(declared_levels(repo, top, levels, &missing)?);
    }
    Ok(current)
}

#[cfg(all(test, unix))]
#[path = "current_declared_tests.rs"]
mod current_declared_tests;
