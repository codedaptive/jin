use crate::{left_out_root::left_out_root, Declared};
use cjin_cases::RunnerConfig;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn without_level(
    tree: &cjin_nodes::Tree, zone_asked: bool, touches: &dyn Fn(&str) -> bool,
    left_out: &BTreeSet<String>, folders: &BTreeSet<String>, runners: &[RunnerConfig],
    read: &dyn Fn(BTreeSet<String>) -> Result<BTreeMap<String, Declared>, String>,
) -> Result<BTreeMap<String, Declared>, String> {
    if zone_asked || !cjin_nodes::undeclared_levels(tree, None).is_empty() {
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
