use crate::scope::within;
use cjin_nodes::{Tree, ROOT};

pub(crate) fn node_overlaps(tree: &Tree, id: &str, root: &str) -> bool {
    let paths = &tree.node(id).unwrap_or_else(|| tree.root()).paths;
    id == ROOT || root.is_empty() || within(paths, root) || paths.iter().any(|p| within(&[root.to_string()], p))
}
