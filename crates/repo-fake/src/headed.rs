use crate::before_read::before_read;
use crate::Fake;
use cjin_repo::{CommitAnswer, FileStates, Files, LiveSet, Repository};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub struct Headed(pub Fake, pub String);

impl Repository for Headed {
    fn head(&self, _: &Path) -> Result<Option<String>, String> {
        before_read()?;
        Ok(Some(self.1.clone()))
    }

    fn commit_of(&self, top: &Path, rev: &str) -> CommitAnswer {
        if rev != "HEAD" {
            return self.0.commit_of(top, rev);
        }
        match before_read() {
            Ok(()) => CommitAnswer::Commit(self.1.clone()),
            Err(e) => CommitAnswer::Fault(e),
        }
    }

    fn live_set(&self, top: &Path) -> Result<Option<LiveSet>, String> {
        self.0.live_set(top)
    }

    fn files(&self, top: &Path) -> Result<Files, String> {
        self.0.files(top)
    }

    fn left_out_files(&self, top: &Path) -> Result<BTreeSet<String>, String> {
        self.0.left_out_files(top)
    }

    fn file_states(&self, top: &Path) -> Result<FileStates, String> {
        self.0.file_states(top)
    }

    fn file_states_at(&self, top: &Path, rev: &str) -> Result<FileStates, String> {
        self.0.file_states_at(top, rev)
    }

    fn blobs(&self, top: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, String> {
        self.0.blobs(top, ids)
    }
}
