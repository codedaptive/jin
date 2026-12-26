use super::{metadata_fault::metadata_fault, run_cargo::run_cargo};
use std::collections::BTreeMap;
use std::path::Path;

pub fn packages(top: &Path, roots: &[String]) -> Result<Vec<(String, String, Vec<String>)>, String> {
    let canonical = cjin_runner::canonical(top).unwrap_or_else(|_| top.to_path_buf());
    let relative = |folder: &Path| -> Option<String> {
        let rest = folder.strip_prefix(&canonical).or_else(|_| folder.strip_prefix(top)).ok()?;
        Some(rest.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"))
    };
    let mut found: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
    let mut workspaces = Vec::new();
    for root in roots {
        let Some(meta) = root_metadata(top, &top.join(root))? else { continue };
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

fn root_metadata(top: &Path, folder: &Path) -> Result<Option<serde_json::Value>, String> {
    let manifest = folder.join("Cargo.toml");
    let explicit = manifest.is_file();
    if !explicit && !folder.is_dir() {
        return Ok(None);
    }
    let manifest = manifest.to_string_lossy();
    let mut args = vec!["metadata", "--no-deps", "--format-version", "1"];
    if explicit {
        args.extend(["--manifest-path", &manifest]);
    }
    args.push("--locked");
    let result = run_cargo(&args, if explicit { top } else { folder }, &[], "listing-timeout",
        &cjin_runner::BoundFaults::default(), "");
    if !explicit && result.as_ref().is_err_and(|e| e.contains("could not find `Cargo.toml`")) {
        return Ok(None);
    }
    metadata_fault(
        &format!("cargo {}", args.join(" ")),
        result.map_err(|e| super::workspace_fault::workspace_fault(top, false, &e).unwrap_or(e)),
    ).map(Some)
}
