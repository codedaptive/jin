use cjin_repo::FileStates;
use cjin_runner::RunFault;
use std::collections::BTreeMap;

#[derive(Default, Clone, Debug)]
pub struct RepoData {
    pub(crate) revisions: BTreeMap<String, FileStates>,
    pub(crate) read_fault: Option<RunFault>,
}

impl<const N: usize> From<[(String, FileStates); N]> for RepoData {
    fn from(revisions: [(String, FileStates); N]) -> Self {
        BTreeMap::from(revisions).into()
    }
}

impl From<BTreeMap<String, FileStates>> for RepoData {
    fn from(revisions: BTreeMap<String, FileStates>) -> Self {
        RepoData { revisions, read_fault: None }
    }
}
