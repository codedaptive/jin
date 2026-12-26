// codechi:test zut
use crate::tracked_files::tracked_files;
use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
use cjin_runner::RunFault;
use std::collections::BTreeSet;
use std::path::Path;

struct Repo {
    allow_files: bool,
}

impl Repository for Repo {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> {
        Ok(None)
    }

    fn files(&self, _: &Path) -> Result<Files, RunFault> {
        assert!(self.allow_files, "unexpected files call");
        Ok(Files { tracked: BTreeSet::from(["a".into(), "b".into()]), ..Files::default() })
    }

    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
}

#[test]
fn reads_tracked_files_only_when_paths_are_left_out() {
    for (left_out, allow_files, expected) in [
        (BTreeSet::new(), false, BTreeSet::new()),
        (BTreeSet::from(["a".into()]), true, BTreeSet::from(["a".into(), "b".into()])),
    ] {
        let repo = Repo { allow_files };
        assert_eq!(tracked_files(&repo, Path::new("/work"), &left_out), Ok(expected), "{left_out:?}");
    }
}
