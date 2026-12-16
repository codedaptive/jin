//! What the compiler read for each local package a build compiled (ruling 79).
use super::rows_from_dep_info::rows_from_dep_info;
use cjin_rows::{Row, RowSource, WT};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// For each package (by cargo's id) a build's messages (`out`, cargo's JSON lines) name, what of it is linked into
/// what uses it: the files the dep-info of its library or procedural macro and of its build script names, and the
/// files its build script said it reruns for (`cargo:rerun-if-changed`). A package whose build script names no such
/// file is rebuilt by cargo when any of its files changes, so it is None: every file of the package. Its programs,
/// examples and test harnesses are left out: nothing links them, so an edit to one makes no other unit stale (a
/// program a test starts is followed through its own producer, a harness through its own dep-info). `base` is the
/// workspace's root and `target` its build folder; `meta` is `cargo metadata` for it.
pub(super) fn compiled_inputs(out: &str, base: &Path, target: &Path, meta: &Value, evaluator: &dyn RowSource)
    -> Result<HashMap<String, Option<Vec<Row>>>, String> {
    let mut inputs: HashMap<String, Option<Vec<Row>>> = HashMap::new();
    for line in out.lines() {
        let Ok(message) = serde_json::from_str::<Value>(line) else { continue };
        let Some(package) = message["package_id"].as_str() else { continue };
        let rows = match message["reason"].as_str() {
            Some("compiler-artifact") if message["profile"]["test"] != true && linked(&message["target"]) => {
                let mut rows = Vec::new();
                for file in message["filenames"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    if let Some(info) = dep_info(Path::new(file)) {
                        rows.extend(rows_from_dep_info(&info, base, target, evaluator)?);
                    }
                }
                Some(rows)
            }
            Some("build-script-executed") => {
                let Some(out_dir) = message["out_dir"].as_str() else { continue };
                let output = Path::new(out_dir).parent().map(|p| p.join("output")).unwrap_or_default();
                let dir = package_dir(meta, package);
                rerun_rows(&output, dir.as_deref(), evaluator)
            }
            _ => continue,
        };
        let entry = inputs.entry(package.to_string()).or_insert_with(|| Some(Vec::new()));
        match (entry.as_mut(), rows) {
            (Some(all), Some(rows)) => all.extend(rows),
            _ => *entry = None,
        }
    }
    for rows in inputs.values_mut().flatten() {
        rows.sort();
        rows.dedup();
    }
    Ok(inputs)
}

/// Whether Cargo target `target` is compiled into what uses its package: a library of any crate type, a procedural
/// macro or a build script; never a program, an example, a test or a bench.
fn linked(target: &Value) -> bool {
    target["kind"].as_array().into_iter().flatten().filter_map(Value::as_str)
        .any(|k| matches!(k, "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro" | "custom-build"))
}

/// The dep-info rustc wrote beside `artifact`: `<name>.d` for `lib<name>.rlib` and the like, `<file>.d` beside an
/// executable, or the one `.d` file in a build script's folder.
fn dep_info(artifact: &Path) -> Option<PathBuf> {
    let stem = artifact.file_stem()?.to_str()?;
    let beside = artifact.with_extension("d");
    if beside.is_file() {
        return Some(beside);
    }
    if let Some(name) = stem.strip_prefix("lib") {
        let info = artifact.with_file_name(format!("{name}.d"));
        if info.is_file() {
            return Some(info);
        }
    }
    let folder = artifact.parent()?;
    if !folder.parent().is_some_and(|p| p.file_name().is_some_and(|n| n == "build")) {
        return None;
    }
    let mut found = std::fs::read_dir(folder).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "d"));
    let first = found.next()?;
    found.next().is_none().then_some(first)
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
