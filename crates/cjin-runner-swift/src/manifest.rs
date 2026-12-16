//! The targets a package's manifest declares, as `swift package dump-package` gives them: what `cjin init` and
//! `cjin new-test` need, which holds while a target's folder does not exist yet (a description would refuse it).
use cjin_cases::path_join;
use serde_json::Value;
use std::path::Path;

/// The targets of the package at `root` (relative to `top`) that `dump` declares: each one's name, folder, the
/// folders of the targets of the package it depends on, and whether it is a test target. A target's folder is its
/// `path` when the manifest gives one, else the first of SwiftPM's own places that exists (`Tests/<name>` for a test
/// target; `Sources/<name>`, `Source/<name>`, `src/<name>` or `srcs/<name>` otherwise). Plugins, binary and system
/// targets build no test and are left out.
pub(crate) fn manifest_units(top: &Path, root: &str, dump: &str) -> Result<Vec<(String, String, Vec<String>, bool)>, String> {
    let value: Value = serde_json::from_str(dump).map_err(|e| format!("{root}/Package.swift: cannot read its manifest: {e}"))?;
    let mut targets: Vec<(String, String, Vec<String>, bool)> = Vec::new();
    for target in value["targets"].as_array().into_iter().flatten() {
        let Some(name) = target["name"].as_str() else { continue };
        let kind = target["type"].as_str().unwrap_or("regular");
        if !matches!(kind, "regular" | "test" | "executable" | "macro") {
            continue;
        }
        let test = kind == "test";
        let folder = match target["path"].as_str() {
            Some(path) => path_join(root, &cjin_cases::normal_path(path)),
            None => {
                let places: &[&str] = if test { &["Tests"] } else { &["Sources", "Source", "src", "srcs"] };
                let found = places.iter().map(|p| path_join(root, &format!("{p}/{name}"))).find(|f| top.join(f).is_dir());
                found.unwrap_or_else(|| path_join(root, &format!("{}/{name}", places[0])))
            }
        };
        let deps = target["dependencies"].as_array().into_iter().flatten()
            .filter_map(|dep| dep["byName"].get(0).or_else(|| dep["target"].get(0)).and_then(Value::as_str)).map(String::from).collect();
        targets.push((name.to_string(), folder, deps, test));
    }
    let folders: Vec<(String, String)> = targets.iter().map(|(name, folder, _, _)| (name.clone(), folder.clone())).collect();
    Ok(targets.into_iter().map(|(name, folder, deps, test)| {
        let deps = deps.iter().filter_map(|d| folders.iter().find(|(n, _)| n == d)).map(|(_, f)| f.clone()).collect();
        (name, folder, deps, test)
    }).collect())
}
