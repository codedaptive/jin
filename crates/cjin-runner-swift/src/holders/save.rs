use super::{load, path};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn save(
    state: &Path,
    root: &str,
    manifest: &str,
    folders: &[String],
    entries: &BTreeMap<String, Vec<String>>,
) {
    let mut holders = load(state, root, Some(manifest));
    holders.retain(|id, _| !folders.iter().any(|folder| id.contains(&format!(":{folder}/::"))));
    holders.extend(entries.iter().map(|(k, v)| (k.clone(), v.clone())));
    let file = path(state, root);
    let saved = json!({ "manifest": manifest, "holders": holders });
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent).and_then(|_| std::fs::write(&file, saved.to_string()));
    }
}
