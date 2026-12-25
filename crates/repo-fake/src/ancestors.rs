use crate::before_read::before_read;
use crate::Fake;
use cjin_repo::{CommitAnswer, FileStates, Files, LiveSet, Repository};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub struct Ancestors(pub Fake, pub BTreeSet<String>);

impl Repository for Ancestors {
    fn head(&self, top: &Path) -> Result<Option<String>, String> {
        self.0.head(top)
    }

    fn commit_of(&self, top: &Path, rev: &str) -> CommitAnswer {
        self.0.commit_of(top, rev)
    }

    fn is_ancestor(&self, _: &Path, commit: &str) -> Result<bool, String> {
        before_read()?;
        Ok(self.1.contains(commit))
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
