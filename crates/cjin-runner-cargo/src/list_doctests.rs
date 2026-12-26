use super::build_cargo::cargo;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

pub(super) fn list_doctests(
    workspace: &Path,
    manifest: &Path,
    packages: &[(String, String)],
    meta: &Value,
    runner: &super::Cargo,
) -> Result<(Option<BTreeMap<String, Vec<String>>>, bool), cjin_runner::RunFault> {
    let Some((lib_to_root, selected)) = libraries(packages, meta) else { return Ok((None, true)) };
    if lib_to_root.is_empty() {
        return Ok((Some(BTreeMap::new()), true));
    }
    let mut command = procio::Cmd::new(cargo());
    command.env = super::rebuild::build_env(runner)?.into_iter().map(|(k, v)| (k.into(), v.into())).collect();
    if let Some(target) = meta["target_directory"].as_str() {
        command.env.push(("CARGO_TARGET_DIR".into(), target.into()));
    }
    command.args = ["test", "--doc", "--no-fail-fast", "--manifest-path"].map(Into::into).into();
    command.args.push(manifest.into());
    for name in selected {
        command.args.extend(["-p", name].map(std::ffi::OsString::from));
    }
    let locked = runner.locked(workspace);
    if locked {
        command.args.push("--locked".into());
    }
    command.args.extend(["--", "--list", "--format", "terse"].map(std::ffi::OsString::from));
    let top = runner.ctx.evaluator.top();
    command.cwd = Some(top.into());
    let mut ended = cjin_runner::run_bounded_merged(&command).map_err(cjin_runner::tool_fault)?;
    runner.bound_faults.keep(&super::fault_key::fault_key(workspace), &mut ended);
    if ended.stop.is_some() || (ended.status.is_none() && ended.bounded) {
        return ended.output(&cjin_runner::command_line(&command), "listing-timeout").map(|_| (None, false));
    }
    if !ended.status.is_some_and(|status| status.success()) {
        if let Some(fault) = super::workspace_fault::workspace_fault(top, locked, &ended.stdout) {
            return Err(cjin_runner::RunFault::Failed(fault));
        }
        return Ok((None, false));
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
    Ok((Some(found), true))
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
