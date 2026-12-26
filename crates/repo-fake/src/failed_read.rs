use crate::{Fake, RepoData};
use cjin_repo::{FileStates, Files};
use cjin_runner::RunFault;
use std::collections::BTreeMap;

impl Fake {
    pub fn failed_read(fault: RunFault) -> Fake {
        Fake(
            Files::default(),
            FileStates::default(),
            RepoData { revisions: BTreeMap::new(), read_fault: Some(fault) },
        )
    }
}
