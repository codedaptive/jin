use crate::scope::within;
use cjin_cases::{path_within, RunnerConfig};
use cjin_nodes::{Tree, ROOT};

pub(crate) fn node_parts(tree: &Tree, id: &str, runner: &RunnerConfig, root: &str) -> Vec<String> {
    let paths = &tree.node(id).unwrap_or_else(|| tree.root()).paths;
    if id != ROOT && matches!(runner.kind.as_str(), "pytest" | "swift") && !within(paths, root) {
        return paths.iter().filter(|path| path_within(root, path)).cloned().collect();
    }
    vec![root.to_string()]
}
