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

/// Dep-info paths of the normal library without reading or hashing source files (`listing_only`).
pub(super) fn library_paths(message: &serde_json::Value, build: &super::CargoBuild, evaluator: &dyn RowSource)
    -> Result<Option<std::collections::BTreeSet<String>>, String> {
    if message["reason"] != "compiler-artifact" || message["profile"]["test"] != false {
        return Ok(None);
    }
    for file in message["filenames"].as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
        let path = Path::new(file);
        if !matches!(path.extension().and_then(|e| e.to_str()), Some("rmeta" | "rlib")) { continue; }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
            let info = path.with_file_name(format!("{stem}.d"));
            if info.is_file() {
                return super::dep_info_paths::dep_info_paths(&info, &build.workspace, &build.target_dir, evaluator).map(Some);
            }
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

/// Whether a package of `packages` (package ids) has a library: a library-only package otherwise builds just the
/// harness, and rustdoc needs the ordinary library too.
pub(super) fn has_library(meta: &serde_json::Value, packages: &[String]) -> bool {
    let Some(members) = meta["workspace_members"].as_array() else { return false };
    meta["packages"].as_array().into_iter().flatten()
        .filter(|p| members.contains(&p["id"]) && p["id"].as_str().is_some_and(|id| packages.iter().any(|w| w == id)))
        .flat_map(|p| p["targets"].as_array().into_iter().flatten())
        .any(|t| matches!(t["kind"][0].as_str(), Some("lib" | "proc-macro")))
}

/// Cargo publishes workspace libraries under short names. Register the compiler's
/// original as well, after checking it against the published bytes.
pub(super) fn archives(output: &str, trace: Option<&cjin_tracer::Traced>) -> Result<String, String> {
    let mut text = String::new();
    for line in output.lines() {
        let mut changed = None;
        if let Ok(mut message) = serde_json::from_str::<serde_json::Value>(line) {
            if message["reason"] == "compiler-artifact" && message["profile"]["test"] == false {
                if let Some((published, original)) = originals(&message, trace)? {
                    let bytes = |p: &Path| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
                    if original != published {
                        if !super::snapshot::same_inode(&original, published) && bytes(&original)? != bytes(published)? {
                            return Err(format!("{} differs from its Cargo library", published.display()));
                        }
                        message["filenames"].as_array_mut().unwrap().insert(0, serde_json::json!(original));
                        changed = Some(message.to_string());
                    }
                }
            }
        }
        text.push_str(changed.as_deref().unwrap_or(line));
        text.push('\n');
    }
    Ok(text)
}

/// An rmeta names the matching archive. A host macro has no rmeta, so use
/// Cargo's own accesses to its hashed dylib, never a directory scan.
fn originals<'a>(message: &'a serde_json::Value, trace: Option<&cjin_tracer::Traced>)
    -> Result<Option<(&'a Path, std::path::PathBuf)>, String> {
    let Some(files) = message["filenames"].as_array() else { return Ok(None) };
    let find = |ext: &str| files.iter().filter_map(|v| v.as_str()).find(|s| s.ends_with(ext)).map(Path::new);
    if let (Some(published), Some(meta)) = (find(".rlib"), find(".rmeta")) {
        return Ok(Some((published, meta.with_extension("rlib"))));
    }
    if message["target"]["kind"][0] != "proc-macro" {
        return Ok(None);
    }
    let Some(trace) = trace else { return Ok(None) };
    let Some(published) = find(std::env::consts::DLL_SUFFIX) else { return Ok(None) };
    let Some(dir) = published.parent().filter(|p| p.ends_with("debug")) else { return Ok(None) };
    let stem = published.file_stem().and_then(|s| s.to_str()).ok_or("invalid macro name")?;
    let dir = super::snapshot::resolved(dir);
    let mut candidates = std::collections::BTreeSet::new();
    for process in trace.processes.values().filter(|p| p.image.file_stem().is_some_and(|s| s == "cargo")) {
        for path in process.paths.keys().filter(|p| p.extension() == published.extension()) {
            let path = super::snapshot::resolved(path);
            let Some(hash) = path.file_stem().and_then(|s| s.to_str())
                .and_then(|s| super::compilation::suffix(s, stem)) else { continue };
            let Ok(relative) = path.strip_prefix(&dir) else { continue };
            let Some(parent) = relative.parent() else { continue };
            let per_unit = parent.starts_with("build") && parent.components().count() == 4
                && parent.ends_with(Path::new(hash).join("out"));
            if (per_unit || parent == Path::new("deps")) && path.is_file() {
                candidates.insert(path);
            }
        }
    }
    if candidates.len() != 1 {
        return Err(format!("expected one traced compiler output for {}: {candidates:?}", published.display()));
    }
    Ok(Some((published, candidates.pop_first().unwrap())))
}
