use super::build_cargo::cargo;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

pub(super) fn list_doctests(
    workspace: &Path,
    packages: &[(String, String)],
    meta: &Value,
    top: &Path,
) -> Option<BTreeMap<String, Vec<String>>> {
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
    if lib_to_root.is_empty() {
        return Some(BTreeMap::new());
    }
    let mut command = procio::Cmd::new(cargo());
    command.env = super::rebuild::build_env().into_iter().map(|(k, v)| (k.into(), v.into())).collect();
    if let Some(target) = meta["target_directory"].as_str() {
        command.env.push(("CARGO_TARGET_DIR".into(), target.into()));
    }
    command.args = ["test", "--doc", "--no-fail-fast", "--manifest-path"].map(Into::into).into();
    command.args.push(workspace.join("Cargo.toml").into());
    for name in selected {
        command.args.extend(["-p", name].map(std::ffi::OsString::from));
    }
    command.args.extend(["--", "--list", "--format", "terse"].map(std::ffi::OsString::from));
    command.cwd = Some(top.into());
    let ended = cjin_runner::run_bounded_merged(&command).ok()?;
    if !ended.status?.success() {
        return None;
    }
    let text = ended.stdout;
    let mut found: BTreeMap<String, Vec<String>> = lib_to_root.values().map(|r| (r.clone(), Vec::new())).collect();
    let mut current = None;
    for line in text.lines() {
        if let Some(lib) = line.trim().strip_prefix("Doc-tests ") {
            current = lib_to_root.get(lib.trim()).cloned();
        } else if let (Some(root), Some(name)) = (&current, line.strip_suffix(": test")) {
            found.entry(root.clone()).or_default().push(name.to_string());
        }
    }
    Some(found)
}
