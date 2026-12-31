use super::{metadata_fault::metadata_fault, run_cargo::run_cargo};
use std::collections::BTreeMap;
use std::path::Path;

pub fn packages(top: &Path, roots: &[String]) -> Result<Vec<(String, String, Vec<String>)>, cjin_runner::RunFault> {
    found_packages(top, roots).map_err(|error| match error {
        cjin_runner::StepFault::Run(run) => run,
        cjin_runner::StepFault::Tool(met) => cjin_runner::RunFault::Failed(met.fault.error(&met.cause)),
    })
}

fn found_packages(top: &Path, roots: &[String]) -> Result<Vec<(String, String, Vec<String>)>, cjin_runner::StepFault> {
    let canonical = crate::cargo_path(top, plain_path::canonical)?;
    let relative = |folder: &Path| -> Result<Option<String>, String> {
        let folder = crate::cargo_path(folder, plain_path::canonical)?;
        Ok(folder.strip_prefix(&canonical).ok().map(|rest| rest.to_string_lossy().replace('\\', "/")))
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
            let Some(folder) = relative(Path::new(manifest).parent().unwrap_or(Path::new("")))? else { continue };
            let mut deps = package["dependencies"].as_array().into_iter().flatten()
                .filter_map(|dep| dep["path"].as_str()).filter_map(|path| relative(Path::new(path)).transpose())
                .collect::<Result<Vec<_>, _>>()?;
            deps.sort();
            deps.dedup();
            found.insert(folder, (name.to_string(), deps));
        }
    }
    Ok(found.into_iter().map(|(folder, (name, deps))| (name, folder, deps)).collect())
}

fn root_metadata(top: &Path, folder: &Path) -> Result<Option<serde_json::Value>, cjin_runner::StepFault> {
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
    let seen = std::time::Instant::now();
    if !explicit && matches!(&result, Err(cjin_runner::StepFault::Run(cjin_runner::RunFault::Failed(e))) if e.contains("could not find `Cargo.toml`")) {
        return Ok(None);
    }
    metadata_fault(
        &format!("cargo {}", args.join(" ")),
        result, top, false, seen,
    ).map(Some)
}
