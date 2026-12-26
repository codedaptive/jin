use crate::{Fake, RepoData};
use cjin_repo::{FileStates, Files};
use std::collections::BTreeMap;

impl Fake {
    pub fn failed_read(fault: String) -> Fake {
        Fake(
            Files::default(),
            FileStates::default(),
            RepoData { revisions: BTreeMap::new(), read_fault: Some(fault) },
        )
    }
}
