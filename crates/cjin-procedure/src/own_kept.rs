use crate::current_declared::current_declared;
use crate::declaration_edits::declaration_edits;
use crate::declared_levels::declared_levels;
use crate::placed_at::placed_at;
use crate::Declared;
use cjin_nodes::Tree;
use cjin_repo::Repository;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(crate) fn own_kept(
    repo: &dyn Repository, top: &Path, config: &cjin_cases::JinConfig, tree: &Tree,
    test_files: &BTreeSet<String>, (file, then, now): (&str, &str, &str), places: &[(String, String)],
) -> Result<bool, RunFault> {
    match declaration_edits(repo, top, test_files, &[(file.to_owned(), then.to_owned(), now.to_owned())])?.get(file) {
        None => Ok(false),
        Some(false) => Ok(true),
        Some(true) => {
            let before = declared_levels(repo, top, &config.levels, &BTreeMap::from([(file.to_owned(), then.to_owned())]))?;
            let after = current_declared(repo, top, &config.levels, &BTreeMap::from([(file.to_owned(), now.to_owned())]))?;
            let placed = |declared: &BTreeMap<String, Declared>, place: (&str, &str)| {
                placed_at(tree, file, declared.get(file).unwrap_or(&Declared::Undeclared), place)
            };
            Ok(places.iter().all(|(node, level)| placed(&before, (node, level)) || !placed(&after, (node, level))))
        }
    }
}

#[cfg(test)]
#[path = "own_kept_tests.rs"]
mod own_kept_tests;
