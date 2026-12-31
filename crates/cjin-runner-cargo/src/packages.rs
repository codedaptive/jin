use super::workspace_packages::workspace_packages;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub fn packages(top: &Path, roots: &[String], end: Option<std::time::Instant>) -> Result<Vec<(String, String, Vec<String>)>, String> {
    let mut found = BTreeMap::new();
    let mut workspaces = BTreeSet::new();
    for root in roots {
        let Some(workspace) = workspace_packages(top, root, end)? else { continue };
        if !workspaces.insert(workspace.root) {
            continue;
        }
        for (name, folder, deps) in workspace.packages {
            found.insert(folder, (name, deps));
        }
    }
    Ok(found.into_iter().map(|(folder, (name, deps))| (name, folder, deps)).collect())
}
