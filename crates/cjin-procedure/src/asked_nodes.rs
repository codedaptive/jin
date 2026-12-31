use cjin_nodes::Tree;
use cjin_repo::FileStates;

pub(crate) struct AskedNodes {
    pub(crate) states: FileStates,
    pub(crate) files: Vec<String>,
    pub(crate) tree: Tree,
    pub(crate) zone_levels: Vec<String>,
    pub(crate) repo_levels: Vec<String>,
    pub(crate) candidates: Vec<String>,
}
