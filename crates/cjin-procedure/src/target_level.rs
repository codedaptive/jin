use cjin_cases::path_within;
use cjin_nodes::Tree;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn target_level(tree: &Tree, folder: &str, declared: &BTreeMap<String, String>) -> Option<String> {
    let folder = folder.trim_end_matches('/');
    let levels: BTreeSet<&String> = declared.iter().filter(|(file, _)| path_within(folder, file))
        .map(|(_, level)| level).collect();
    tree.levels().iter().find(|level| levels.contains(level)).cloned()
}
