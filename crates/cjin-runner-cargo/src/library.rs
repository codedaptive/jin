//! Inputs of the normal library linked into a test target.

use super::rows_from_dep_info::rows_from_dep_info;
use cjin_rows::{Row, RowSource};
use std::path::Path;

/// Cargo names the archive libNAME-HASH.rlib and rustc writes NAME-HASH.d beside it.
pub(super) fn library_rows(
    message: &serde_json::Value,
    build: &super::CargoBuild,
    evaluator: &dyn RowSource,
) -> Result<Option<Vec<Row>>, String> {
    if message["reason"] != "compiler-artifact" || message["profile"]["test"] != false {
        return Ok(None);
    }
    for file in message["filenames"].as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
        let path = Path::new(file);
        if path.extension().is_none_or(|ext| ext != "rlib") {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
            let info = path.with_file_name(format!("{stem}.d"));
            return rows_from_dep_info(&info, &build.workspace, &build.target_dir, evaluator).map(Some);
        }
    }
    Ok(None)
}

/// Only the harness uses its test-profile inputs. Keep unrelated build inputs in the shared graph.
pub(super) fn separate_profiles(build: &mut super::CargoBuild, evaluator: &dyn RowSource) -> Result<(), String> {
    let Some(name) = &build.library_target else { return Ok(()) };
    let Some(binary) = build.binaries.get(&format!("unit/{name}")) else { return Ok(()) };
    let harness = rows_from_dep_info(&binary.with_extension("d"), &build.workspace, &build.target_dir, evaluator)?;
    let sources: std::collections::BTreeSet<_> = harness.iter().chain(&build.library).collect();
    build.graph.retain(|row| !sources.contains(row));
    Ok(())
}

/// A library-only package otherwise builds just the harness. Rustdoc needs the ordinary library too.
pub(super) fn has_library(meta: &serde_json::Value) -> bool {
    let Some(members) = meta["workspace_members"].as_array() else { return false };
    meta["packages"].as_array().into_iter().flatten().filter(|p| members.contains(&p["id"]))
        .flat_map(|p| p["targets"].as_array().into_iter().flatten())
        .any(|t| matches!(t["kind"][0].as_str(), Some("lib" | "proc-macro")))
}

/// With --lib Cargo reports the published archive. Its metadata names the original rustdoc loads.
/// Verify both before adding the original to the list of outputs.
pub(super) fn archives(output: &str) -> Result<String, String> {
    let mut text = String::new();
    for line in output.lines() {
        let mut changed = None;
        if line.contains(".rmeta") && line.contains(".rlib") {
            if let Ok(mut m) = serde_json::from_str::<serde_json::Value>(line) {
                if let Some(files) = m["filenames"].as_array_mut() {
                    let find = |ext: &str| files.iter().filter_map(|v| v.as_str()).find(|s| s.ends_with(ext)).map(Path::new);
                    if let (Some(published), Some(meta)) = (find(".rlib"), find(".rmeta")) {
                        let original = meta.with_extension("rlib");
                        if original != published {
                            let bytes = |p: &Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
                            if bytes(&original)? != bytes(published)? {
                                return Err(format!("{} differs from its Cargo archive", published.display()));
                            }
                            files.insert(0, serde_json::json!(original));
                            changed = Some(m.to_string());
                        }
                    }
                }
            }
        }
        text.push_str(changed.as_deref().unwrap_or(line));
        text.push('\n');
    }
    Ok(text)
}
