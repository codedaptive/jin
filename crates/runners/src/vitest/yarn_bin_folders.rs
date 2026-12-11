//! `yarn_bin_folders`: the `node_modules/.bin` folders yarn 1's exec puts first on PATH.

use std::path::{Component, Path, PathBuf};

use super::package_workspaces::package_workspaces;
use super::workspace_member::workspace_member;

/// The `node_modules/.bin` folders yarn 1's exec puts first on PATH for a run started in `cwd`, in its order, with
/// yarn's global link folder left out (yarn 1.22 cli.js `makeEnv`: yarn's folder's bin, the link folder's bin, the
/// workspace root's bin). Yarn's folder is the nearest of `cwd` and its ancestors holding a package.json (`read`
/// gives its text), else `cwd` (cli.js `findProjectRoot`, which looks for package.json alone). The workspace root,
/// read from package.json and yarn.json files, follows when there is one and it is not yarn's folder. Folders are
/// not checked for existence; the caller's PATH lookup does that.
///
/// Like yarn, the walks go above any repository root, up to the filesystem root.
pub(crate) fn yarn_bin_folders(cwd: &Path, read: &dyn Fn(&Path) -> Option<String>) -> Vec<PathBuf> {
    let project = cwd.ancestors().find(|dir| read(&dir.join("package.json")).is_some()).unwrap_or(cwd);
    let mut folders = vec![project.join("node_modules").join(".bin")];
    if let Some(root) = workspace_root(project, read).filter(|root| *root != project) {
        folders.push(root.join("node_modules").join(".bin"));
    }
    folders
}

/// The workspace root of `project`, found as cli.js `findWorkspaceRoot` does: walking up from `project` (itself
/// included), the first manifest declaring workspaces decides. A folder's manifest is its package.json, else its
/// yarn.json (cli.js `findManifest` tries the registries' manifests in that order and takes the first that exists),
/// so a package.json without workspaces hides the folder's yarn.json. The deciding manifest's folder is the root
/// when it is `project` or `project`'s path relative to it is one of its workspaces; else there is no root, and the
/// walk stops either way.
fn workspace_root<'a>(project: &'a Path, read: &dyn Fn(&Path) -> Option<String>) -> Option<&'a Path> {
    let manifest = |dir: &Path| read(&dir.join("package.json")).or_else(|| read(&dir.join("yarn.json")));
    let (root, patterns) = project.ancestors().find_map(|dir| Some((dir, package_workspaces(&manifest(dir)?)?)))?;
    let relative: Vec<String> = project
        .strip_prefix(root)
        .ok()?
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    (root == project || workspace_member(&patterns, &relative.join("/"))).then_some(root)
}
