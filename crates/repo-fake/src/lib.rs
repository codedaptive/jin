mod ancestors;
mod before_read;
mod failed_read;
mod headed;
mod repo_data;
pub use ancestors::Ancestors;
pub use headed::Headed;
pub use repo_data::RepoData;

use before_read::before_read;
use cjin_repo::{CommitAnswer, FileStates, Files, LiveSet, Repository};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub struct Fake(pub Files, pub FileStates, pub RepoData);

impl Repository for Fake {
    fn head(&self, _: &Path) -> Result<Option<String>, String> {
        before_read()?;
        match &self.2.read_fault {
            Some(fault) => Err(fault.clone()),
            None => Ok(None),
        }
    }

    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer {
        match (before_read(), &self.2.read_fault) {
            (Err(e), _) => CommitAnswer::Fault(e),
            (Ok(()), Some(fault)) => CommitAnswer::Fault(fault.clone()),
            (Ok(()), None) => CommitAnswer::NoCommit,
        }
    }

    fn live_set(&self, _: &Path) -> Result<Option<LiveSet>, String> {
        before_read()?;
        Ok(None)
    }

    fn files(&self, _: &Path) -> Result<Files, String> {
        before_read()?;
        Ok(self.0.clone())
    }

    fn left_out_files(&self, _: &Path) -> Result<BTreeSet<String>, String> {
        before_read()?;
        Ok(BTreeSet::new())
    }

    fn file_states(&self, _: &Path) -> Result<FileStates, String> {
        before_read()?;
        Ok(self.1.clone())
    }

    fn file_states_at(&self, _: &Path, rev: &str) -> Result<FileStates, String> {
        before_read()?;
        self.2.revisions.get(rev).cloned().ok_or_else(|| format!("{rev} is not a revision here."))
    }

    fn blobs(&self, _: &Path, _: &[String]) -> Result<BTreeMap<String, Vec<u8>>, String> {
        before_read()?;
        Ok(BTreeMap::new())
    }
}
