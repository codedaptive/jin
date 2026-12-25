use cjin_cases::path_within;
use cjin_nodes::Tree;

pub(crate) fn target_owner(tree: &Tree, folder: &str, level: &str) -> Option<String> {
    let folder = folder.trim_end_matches('/');
    let inside = tree.root().files.iter().find(|file| path_within(folder, file))?;
    tree.owner(inside, level).ok().map(|owner| owner.id.clone())
}
