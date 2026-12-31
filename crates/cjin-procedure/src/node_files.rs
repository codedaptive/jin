use cjin_nodes::Node;
use cjin_repo::FileStates;
use std::collections::BTreeMap;

pub(crate) fn node_files(node: &Node, states: &FileStates) -> BTreeMap<String, String> {
    node.files.iter().map(|f| (f.clone(), states.file(f).to_owned())).collect()
}

#[cfg(test)]
#[path = "node_files_tests.rs"]
mod node_files_tests;
