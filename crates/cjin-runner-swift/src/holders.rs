use crate::Kept;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn path(state: &Path, root: &str) -> PathBuf {
    let name = crate::package_name::package_name(root);
    state.join("swift").join("holders").join(format!("{name}.json"))
}

pub(crate) fn load(state: &Path, root: &str, manifest: &str) -> BTreeMap<String, Kept> {
    let Ok(text) = std::fs::read_to_string(path(state, root)) else { return BTreeMap::new() };
    let Ok(saved) = serde_json::from_str::<Value>(&text) else { return BTreeMap::new() };
    if saved["manifest"].as_str() != Some(manifest) {
        return BTreeMap::new();
    }
    let Some(map) = saved["holders"].as_object() else { return BTreeMap::new() };
    map.iter().filter_map(|(id, entry)| {
        let holders = serde_json::from_value(entry.get("holders")?.clone()).ok()?;
        let file = serde_json::from_value(entry.get("file")?.clone()).ok()?;
        Some((id.clone(), Kept { holders, file }))
    }).collect()
}

pub(crate) fn save(
    state: &Path,
    root: &str,
    manifest: &str,
    folders: &[String],
    entries: &BTreeMap<String, Kept>,
) {
    let mut holders = load(state, root, manifest);
    holders.retain(|id, _| !folders.iter().any(|folder| id.contains(&format!(":{folder}/::"))));
    holders.extend(entries.iter().map(|(k, v)| (k.clone(), v.clone())));
    let holders: BTreeMap<_, _> = holders.into_iter().map(|(id, kept)| {
        (id, json!({ "holders": kept.holders, "file": kept.file }))
    }).collect();
    let file = path(state, root);
    let saved = json!({ "manifest": manifest, "holders": holders });
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent).and_then(|_| std::fs::write(&file, saved.to_string()));
    }
}
