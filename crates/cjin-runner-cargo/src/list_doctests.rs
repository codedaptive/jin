//! Listing the doctests of many packages of one workspace in one cargo run.

use super::build_cargo::cargo;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

/// The doctest names of each library of `packages` (package name to root), from one
/// `cargo test --doc -- --list` that selects those packages alone (`-p <name>` each, never `--workspace`). cargo's `Doc-tests <lib>` header (stderr) and rustdoc's list (stdout) share one pipe, so each
/// list follows its header. None when the run fails or the invocation's deadline stops it; each package is then listed
/// alone, under the same deadline.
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
    let (reader, writer) = std::io::pipe().ok()?;
    let mut command = Command::new(cargo());
    command.envs(super::rebuild::build_env());
    if let Some(target) = meta["target_directory"].as_str() {
        command.env("CARGO_TARGET_DIR", target);
    }
    command.args(["test", "--doc", "--no-fail-fast", "--manifest-path"]).arg(workspace.join("Cargo.toml"));
    for name in selected {
        command.args(["-p", name]);
    }
    command.args(["--", "--list", "--format", "terse"]).current_dir(top);
    command.stdout(writer.try_clone().ok()?).stderr(writer);
    command.stdin(std::process::Stdio::null());
    let mut child = cjin_runner::own_group(&mut command).spawn().ok()?;
    drop(command);
    let pipes = cjin_runner::Pipes::merged(reader);
    let status = cjin_runner::wait_bounded(&mut child, cjin_runner::build_limit().0).ok()?;
    let text = String::from_utf8(pipes.finish().0).ok()?;
    if !status?.success() {
        return None;
    }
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
