use cjin_repo::{FileStates, Files, LiveSet, Repository};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub struct Fake(pub Files, pub FileStates, pub BTreeMap<String, FileStates>);

fn before_read() -> Result<(), String> {
    if cjin_runner::stop_requested() {
        return Err(cjin_runner::told_to_stop("a git read"));
    }
    Ok(())
}

impl Repository for Fake {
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
        self.2.get(rev).cloned().ok_or_else(|| format!("{rev} is not a revision here."))
    }

    fn blobs(&self, _: &Path, _: &[String]) -> Result<BTreeMap<String, Vec<u8>>, String> {
        before_read()?;
        Ok(BTreeMap::new())
    }
}
