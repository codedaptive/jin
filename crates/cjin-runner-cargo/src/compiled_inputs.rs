use super::rows_from_dep_info::rows_from_dep_info;
use cjin_rows::{Row, RowSource, WT};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

#[path = "compiled.rs"]
mod compiled;
pub(super) use compiled::Compiled;

pub(super) fn compiled_inputs(out: &str, base: &Path, target: &Path, meta: &Value, evaluator: &dyn RowSource, tracked: &BTreeSet<String>)
    -> Result<HashMap<String, Compiled>, String> {
    let mut inputs: HashMap<String, Compiled> = HashMap::new();
    for line in out.lines() {
        let Ok(message) = serde_json::from_str::<Value>(line) else { continue };
        let Some(package) = message["package_id"].as_str() else { continue };
        let (rows, script) = match message["reason"].as_str() {
            Some("compiler-artifact") if message["profile"]["test"] != true && linked(&message["target"]) => {
                let rows = artifact_rows(&message, base, target, evaluator, tracked)?;
                (rows, message["target"]["kind"].as_array().into_iter().flatten().any(|k| k == "custom-build"))
            }
            Some("build-script-executed") => {
                let Some(out_dir) = message["out_dir"].as_str() else { continue };
                let output = Path::new(out_dir).parent().map(|p| p.join("output")).unwrap_or_default();
                let dir = package_dir(meta, package);
                (rerun_rows(&output, dir.as_deref(), target, evaluator, tracked), true)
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

pub(super) fn artifact_rows(message: &Value, base: &Path, target: &Path, evaluator: &dyn RowSource, tracked: &BTreeSet<String>) -> Result<Option<Vec<Row>>, String> {
    let mut rows = None;
    for file in message["filenames"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        for info in dep_info(Path::new(file)) {
            if let Some(read) = rows_from_dep_info(&info, base, target, evaluator, tracked)? {
                rows.get_or_insert_with(Vec::new).extend(read);
                break;
            }
        }
    }
    Ok(rows)
}

pub(super) fn dep_info(artifact: &Path) -> Vec<PathBuf> {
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

fn rerun_rows(output: &Path, package: Option<&Path>, target: &Path, evaluator: &dyn RowSource, tracked: &BTreeSet<String>) -> Option<Vec<Row>> {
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
        walk_rerun(package?.join(path), target, evaluator, tracked, &mut rows)?;
    }
    said.then_some(rows)
}

fn walk_rerun(path: PathBuf, target: &Path, evaluator: &dyn RowSource, tracked: &BTreeSet<String>, rows: &mut Vec<Row>) -> Option<()> {
    let top = evaluator.top();
    let mut pending = vec![(path, std::rc::Rc::new(Vec::<PathBuf>::new()))];
    while let Some((at, above)) = pending.pop() {
        if !at.starts_with(top) || super::build_output::build_output(&at, top, target, tracked) {
            continue;
        }
        if !at.is_dir() {
            let rel = at.strip_prefix(top).ok()?;
            rows.push(evaluator.now(WT, &rel.to_string_lossy().replace('\\', "/")));
            continue;
        }
        let real = at.canonicalize().ok()?;
        if above.contains(&real) {
            continue;
        }
        let mut chain = (*above).clone();
        chain.push(real);
        let chain = std::rc::Rc::new(chain);
        pending.extend(std::fs::read_dir(&at).ok()?.flatten().map(|entry| (entry.path(), chain.clone())));
    }
    Some(())
}

#[cfg(test)]
#[path = "compiled_inputs_tests.rs"]
mod tests;
