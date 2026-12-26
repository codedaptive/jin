use crate::{left_out_root::left_out_root, Declared};
use cjin_cases::RunnerConfig;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn without_level(
    tree: &cjin_nodes::Tree, zone_asked: bool, touches: &dyn Fn(&str) -> bool,
    left_out: &BTreeSet<String>, folders: &BTreeSet<String>, runners: &[RunnerConfig],
    read: &dyn Fn(BTreeSet<String>) -> Result<BTreeMap<String, Declared>, cjin_runner::RunFault>,
) -> Result<BTreeMap<String, Declared>, cjin_runner::RunFault> {
    if !crate::undeclared_gate_open::undeclared_gate_open(tree, zone_asked) {
        return Ok(BTreeMap::new());
    }
    let files = tree.unzoned().into_iter()
        .filter(|file| touches(file) && !left_out_root(file, left_out, folders))
        .filter(|file| !file.match_indices('/').any(|(end, _)| folders.contains(&file[..end])))
        .filter(|file| runners.iter().any(|runner| runner.lists(file)))
        .map(String::from).collect();
    let mut candidates = read(files)?;
    candidates.retain(|_, level| matches!(level, Declared::Undeclared | Declared::Unlisted(_)));
    Ok(candidates)
}
