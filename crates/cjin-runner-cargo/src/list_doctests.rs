use super::build_cargo::cargo;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

pub(super) fn list_doctests(
    workspace: &Path,
    packages: &[(String, String)],
    meta: &Value,
    runner: &super::Cargo,
) -> Result<Option<BTreeMap<String, Vec<String>>>, String> {
    let Some((lib_to_root, selected)) = libraries(packages, meta) else { return Ok(None) };
    if lib_to_root.is_empty() {
        return Ok(Some(BTreeMap::new()));
    }
    let mut command = Command::new(cargo());
    command.envs(super::rebuild::build_env(runner, "listing-timeout")?);
    if let Some(target) = meta["target_directory"].as_str() {
        command.env("CARGO_TARGET_DIR", target);
    }
    command.args(["test", "--doc", "--no-fail-fast", "--manifest-path"]).arg(workspace.join("Cargo.toml"));
    for name in selected {
        command.args(["-p", name]);
    }
    command.args(["--", "--list", "--format", "terse"]).current_dir(runner.ctx.evaluator.top());
    let ended = cjin_runner::run_bounded_merged(&mut command).map_err(cjin_runner::tool_fault)?;
    if !ended.status.is_some_and(|status| status.success()) {
        return Ok(None);
    }
    let mut found: BTreeMap<String, Vec<String>> = lib_to_root.values().map(|r| (r.clone(), Vec::new())).collect();
    let mut current = None;
    for line in ended.stdout.lines() {
        if let Some(lib) = line.trim().strip_prefix("Doc-tests ") {
            current = lib_to_root.get(lib.trim()).cloned();
        } else if let (Some(root), Some(name)) = (&current, line.strip_suffix(": test")) {
            found.entry(root.clone()).or_default().push(name.to_string());
        }
    }
    Ok(Some(found))
}

fn libraries<'a>(packages: &'a [(String, String)], meta: &Value) -> Option<(BTreeMap<String, String>, Vec<&'a str>)> {
    let mut lib_to_root = BTreeMap::new();
    let mut selected = Vec::new();
    for (name, root) in packages {
        let package = meta["packages"].as_array()?.iter().find(|p| p["name"] == name.as_str())?;
        let lib = package["targets"]
            .as_array()?
            .iter()
            .find(|t| t["kind"].as_array().is_some_and(|k| k.iter().any(|k| k == "lib" || k == "proc-macro")));
        if let Some(lib) = lib.and_then(|t| t["name"].as_str()) {
            lib_to_root.insert(lib.replace('-', "_"), root.clone());
            selected.push(name.as_str());
        }
    }
    Some((lib_to_root, selected))
}
