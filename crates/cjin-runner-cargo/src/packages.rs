//! The packages of the cargo workspaces a runner's roots lie in, as cargo lists them.
use super::build_cargo::cargo;
use super::run_command::run_command;
use std::collections::BTreeMap;
use std::path::Path;

/// Every package of the cargo workspace holding each of `roots`, from `cargo metadata --no-deps`, read once per
/// workspace: its name, its folder relative to `top` with `/` separators (empty at the top), and the folders of the
/// packages inside `top` it depends on (normal, dev and build dependencies given by path). A package outside `top`
/// is left out. Sorted by folder.
pub fn packages(top: &Path, roots: &[String]) -> Result<Vec<(String, String, Vec<String>)>, String> {
    let canonical = top.canonicalize().unwrap_or_else(|_| top.to_path_buf());
    let relative = |folder: &Path| -> Option<String> {
        let rest = folder.strip_prefix(&canonical).or_else(|_| folder.strip_prefix(top)).ok()?;
        Some(rest.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
    };
    let mut found: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
    let mut workspaces = Vec::new();
    for root in roots {
        let mut folder = top.join(root);
        while !folder.join("Cargo.toml").is_file() && folder != top {
            let Some(up) = folder.parent() else { break };
            folder = up.to_path_buf();
        }
        let manifest = folder.join("Cargo.toml");
        if !manifest.is_file() || relative(&folder).is_some_and(|rel| found.contains_key(&rel)) {
            continue;
        }
        let text = run_command(&cargo(), &["metadata", "--no-deps", "--format-version", "1", "--manifest-path", &manifest.to_string_lossy()], top)?;
        let meta: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("cargo metadata: {e}"))?;
        let workspace = meta["workspace_root"].as_str().unwrap_or_default().to_string();
        if workspaces.contains(&workspace) {
            continue;
        }
        workspaces.push(workspace);
        for package in meta["packages"].as_array().into_iter().flatten() {
            let (Some(name), Some(manifest)) = (package["name"].as_str(), package["manifest_path"].as_str()) else { continue };
            let Some(folder) = relative(Path::new(manifest).parent().unwrap_or(Path::new(""))) else { continue };
            let mut deps: Vec<String> = package["dependencies"].as_array().into_iter().flatten()
                .filter_map(|dep| dep["path"].as_str()).filter_map(|path| relative(Path::new(path))).collect();
            deps.sort();
            deps.dedup();
            found.insert(folder, (name.to_string(), deps));
        }
    }
    Ok(found.into_iter().map(|(folder, (name, deps))| (name, folder, deps)).collect())
}
