use crate::answering_note::answering_note;
use crate::kept_listings::kept_listings;
use cjin_cases::{source_key, FileRoles, RunnerConfig};
use cjin_repo::{FileStates, Repository};
use cjin_runner::RunFault;
use cjin_store::Store;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn answering_roles(
    store: &dyn Store, repo: &dyn Repository, top: &Path, states: &FileStates, runners: &[RunnerConfig],
) -> Result<BTreeMap<String, FileRoles>, RunFault> {
    let notes = kept_listings(store)?;
    let mut answers = BTreeMap::new();
    for runner in runners {
        for root in &runner.roots {
            let source = source_key(&runner.name, &root.path);
            if let Some(Some(roles)) = answering_note(&notes, repo, top, states, &source)? {
                answers.insert(source, roles);
            }
        }
    }
    Ok(answers)
}
