//! Persist the candidate source files of unplaced Swift tests per package root, keyed by `Package.swift`'s hash,
//! so `--plan` and runs reusing stored inventories still know which declared file holds each unplaced test.
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Path of the persisted unplaced-holders file for `root` under `state`.
fn path(state: &Path, root: &str) -> PathBuf {
    let name = if root.is_empty() { "_top".to_string() } else { root.replace('/', "%") };
    state.join("swift").join("holders").join(format!("{name}.json"))
}

/// Loads saved unplaced-test holders for `root` when `Package.swift`'s hash still matches `manifest`.
pub(crate) fn load(state: &Path, root: &str, manifest: &str) -> BTreeMap<String, Vec<String>> {
    let Ok(text) = std::fs::read_to_string(path(state, root)) else { return BTreeMap::new() };
    let Ok(saved) = serde_json::from_str::<Value>(&text) else { return BTreeMap::new() };
    if saved["manifest"].as_str() != Some(manifest) {
        return BTreeMap::new();
    }
    let Some(map) = saved["holders"].as_object() else { return BTreeMap::new() };
    map.iter().map(|(id, list)| {
        let files = list.as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
        (id.clone(), files)
    }).collect()
}

/// Updates saved unplaced-test holders for `root`, replacing entries under `folders` with `entries`.
pub(crate) fn save(
    state: &Path,
    root: &str,
    manifest: &str,
    folders: &[String],
    entries: &BTreeMap<String, Vec<String>>,
) {
    let mut holders = load(state, root, manifest);
    holders.retain(|id, _| !folders.iter().any(|folder| id.contains(&format!(":{folder}/::"))));
    holders.extend(entries.iter().map(|(k, v)| (k.clone(), v.clone())));
    let file = path(state, root);
    let saved = json!({ "manifest": manifest, "holders": holders });
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent).and_then(|_| std::fs::write(&file, saved.to_string()));
    }
}
