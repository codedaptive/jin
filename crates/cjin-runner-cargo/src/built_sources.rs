use super::compilation::Compilation;
use super::compiled_inputs::{artifact_rows, dep_info, Compiled};
use super::package_spec::package_spec;
use super::sources::Sources;
use cjin_rows::{Row, RowSource};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

pub(super) fn built_sources(
    out: &str, compiled: &HashMap<String, Compiled>, base: &Path, target: &Path,
    meta: &Value, evaluator: &dyn RowSource, tracked: &BTreeSet<String>,
) -> Sources {
    let mut artifacts: HashMap<String, Vec<Value>> = HashMap::new();
    let mut scripts = BTreeSet::new();
    for message in out.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
        let Some(id) = message["package_id"].as_str() else { continue };
        match message["reason"].as_str() {
            Some("compiler-artifact") => artifacts.entry(id.to_owned()).or_default().push(message),
            Some("build-script-executed") => { scripts.insert(id.to_owned()); }
            _ => continue,
        }
    }
    meta["packages"].as_array().into_iter().flatten().filter(|p| !Compilation::pinned(p)).filter_map(|p| {
        let id = p["id"].as_str()?;
        if !scripts.contains(id) && has_build_script(p) {
            return None;
        }
        let mut rows = match compiled.get(id) {
            Some(inputs) => inputs.script.clone()?,
            None => Vec::new(),
        };
        for message in artifacts.get(id)? {
            rows.extend(artifact_rows(message, base, target, evaluator, tracked).ok()??);
            if embeds_manifest_dir(message) {
                rows.push(Row::new("folder", "CARGO_MANIFEST_DIR", cjin_rows::blob_id(evaluator.top().to_string_lossy().as_bytes())));
            }
        }
        rows.sort();
        rows.dedup();
        Some((package_spec(p)?, rows))
    }).collect()
}

fn has_build_script(package: &Value) -> bool {
    package["targets"].as_array().into_iter().flatten()
        .flat_map(|target| target["kind"].as_array().into_iter().flatten())
        .any(|kind| kind == "custom-build")
}

fn embeds_manifest_dir(message: &Value) -> bool {
    message["filenames"].as_array().into_iter().flatten().filter_map(Value::as_str)
        .flat_map(|file| dep_info(Path::new(file)))
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .any(|text| text.lines().any(|line| line.starts_with("# env-dep:CARGO_MANIFEST_DIR=")))
}

#[cfg(test)]
#[path = "built_sources_tests.rs"]
mod tests;
