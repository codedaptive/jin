use std::collections::BTreeSet;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct LeftOutPaths {
    pub left_out: BTreeSet<String>,
    pub tracked: BTreeSet<String>,
    pub folders: BTreeSet<String>,
}
