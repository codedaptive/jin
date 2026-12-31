use super::{run_cargo::run_cargo, workspace::Workspace};
use std::path::Path;

#[cfg(test)]
#[path = "workspace_packages_tests.rs"]
mod tests;

pub(super) fn workspace_packages(top: &Path, root: &str, end: Option<std::time::Instant>) -> Result<Option<Workspace>, String> {
    let start = top.join(root);
    let Some(manifest) = start.ancestors().take_while(|folder| folder.starts_with(top))
        .map(|folder| folder.join("Cargo.toml")).find(|path| path.is_file()) else {
        return Ok(None);
    };
    let text = run_cargo(
        &["metadata", "--no-deps", "--format-version", "1", "--manifest-path", &manifest.to_string_lossy(), "--locked"],
        top, &[], "listing-timeout", end,
    )?;
    let meta: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("cargo metadata: {e}"))?;
    let canonical = top.canonicalize().unwrap_or_else(|_| top.to_path_buf());
    let relative = |folder: &Path| -> Option<String> {
        let rest = folder.strip_prefix(&canonical).or_else(|_| folder.strip_prefix(top)).ok()?;
        Some(cjin_cases::normal_path(&rest.to_string_lossy()))
    };
    let root = meta["workspace_root"].as_str().and_then(|path| relative(Path::new(path))).unwrap_or_default();
    let mut packages = Vec::new();
    for package in meta["packages"].as_array().into_iter().flatten() {
        let (Some(name), Some(manifest)) = (package["name"].as_str(), package["manifest_path"].as_str()) else { continue };
        let Some(folder) = Path::new(manifest).parent().and_then(relative) else { continue };
        let mut deps: Vec<String> = package["dependencies"].as_array().into_iter().flatten()
            .filter_map(|dep| dep["path"].as_str()).filter_map(|path| relative(Path::new(path))).collect();
        deps.sort();
        deps.dedup();
        packages.push((name.to_string(), folder, deps));
    }
    Ok(Some(Workspace { root, packages }))
}
