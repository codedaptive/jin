use super::rows_from_dep_info::rows_from_dep_info;
use cjin_rows::{Row, RowSource, WT};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub(super) struct Compiled {
    pub library: Option<Vec<Row>>,
    pub script: Option<Vec<Row>>,
}

pub(super) fn compiled_inputs(out: &str, base: &Path, target: &Path, meta: &Value, evaluator: &dyn RowSource)
    -> Result<HashMap<String, Compiled>, String> {
    let mut inputs: HashMap<String, Compiled> = HashMap::new();
    for line in out.lines() {
        let Ok(message) = serde_json::from_str::<Value>(line) else { continue };
        let Some(package) = message["package_id"].as_str() else { continue };
        let (rows, script) = match message["reason"].as_str() {
            Some("compiler-artifact") if message["profile"]["test"] != true && linked(&message["target"]) => {
                let rows = artifact_rows(&message, base, target, evaluator)?;
                (rows, message["target"]["kind"].as_array().into_iter().flatten().any(|k| k == "custom-build"))
            }
            Some("build-script-executed") => {
                let Some(out_dir) = message["out_dir"].as_str() else { continue };
                let output = Path::new(out_dir).parent().map(|p| p.join("output")).unwrap_or_default();
                let dir = package_dir(meta, package);
                (rerun_rows(&output, dir.as_deref(), evaluator), true)
            }
            _ => continue,
        };
        let entry = inputs.entry(package.to_string()).or_insert_with(|| Compiled { library: Some(vec![]), script: Some(vec![]) });
        let known = if script { &mut entry.script } else { &mut entry.library };
        match rows {
            Some(rows) => {
                if let Some(all) = known.as_mut() {
                    all.extend(rows);
                }
            }
            None => *known = None,
        }
    }
    for compiled in inputs.values_mut() {
        for rows in compiled.library.iter_mut().chain(compiled.script.as_mut()) {
            rows.sort();
            rows.dedup();
        }
    }
    Ok(inputs)
}

/// Whether Cargo target `target` is compiled into what uses its package: a library of any crate type, a procedural
/// macro or a build script; never a program, an example, a test or a bench.
fn linked(target: &Value) -> bool {
    target["kind"].as_array().into_iter().flatten().filter_map(Value::as_str)
        .any(|k| matches!(k, "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro" | "custom-build"))
}

fn artifact_rows(message: &Value, base: &Path, target: &Path, evaluator: &dyn RowSource) -> Result<Option<Vec<Row>>, String> {
    let mut rows = None;
    for file in message["filenames"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        for info in dep_info(Path::new(file)) {
            if let Some(read) = rows_from_dep_info(&info, base, target, evaluator)? {
                rows.get_or_insert_with(Vec::new).extend(read);
                break;
            }
        }
    }
    Ok(rows)
}

fn dep_info(artifact: &Path) -> Vec<PathBuf> {
    let mut candidates = vec![artifact.with_extension("d")];
    if let Some(name) = artifact.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
        candidates.push(artifact.with_file_name(format!("{name}.d")));
    }
    let Some(folder) = artifact.parent() else { return candidates };
    if folder.parent().and_then(Path::file_name).is_some_and(|n| n == "build") {
        let Ok(entries) = std::fs::read_dir(folder) else { return candidates };
        let mut found = entries.filter_map(|entry| match entry {
            Ok(e) if e.path().extension().is_some_and(|ext| ext == "d") => Some(Ok(e.path())),
            Ok(_) => None,
            Err(e) => Some(Err(e)),
        });
        if let (Some(Ok(path)), None) = (found.next(), found.next()) {
            candidates.push(path);
        }
    }
    candidates
}

/// The folder of the package with cargo id `id`.
fn package_dir(meta: &Value, id: &str) -> Option<PathBuf> {
    meta["packages"].as_array()?.iter().find(|p| p["id"] == id)
        .and_then(|p| Path::new(p["manifest_path"].as_str()?).parent().map(Path::to_path_buf))
}

/// The worktree files a build script's `output` names with `rerun-if-changed` (a folder: every file under it), as rows;
/// Some(empty) when it names none but some `rerun-if-env-changed`; None when it names neither (cargo then reruns it
/// for any file of its package), or it cannot be read.
fn rerun_rows(output: &Path, package: Option<&Path>, evaluator: &dyn RowSource) -> Option<Vec<Row>> {
    let text = std::fs::read_to_string(output).ok()?;
    let mut rows = Vec::new();
    let mut said = false;
    for line in text.lines() {
        let line = line.trim();
        let directive = line.strip_prefix("cargo::").or_else(|| line.strip_prefix("cargo:")).unwrap_or("");
        if directive.starts_with("rerun-if-env-changed=") {
            said = true;
        }
        let Some(path) = directive.strip_prefix("rerun-if-changed=") else { continue };
        said = true;
        let path = package?.join(path);
        let mut pending = vec![path];
        while let Some(at) = pending.pop() {
            if at.is_dir() {
                pending.extend(std::fs::read_dir(&at).ok()?.flatten().map(|e| e.path()));
            } else if let Ok(rel) = at.strip_prefix(evaluator.top()) {
                rows.push(evaluator.now(WT, &rel.to_string_lossy().replace('\\', "/")));
            }
        }
    }
    said.then_some(rows)
}

#[cfg(test)]
#[path = "compiled_inputs_tests.rs"]
mod tests;
