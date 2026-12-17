use super::path;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

fn read(state: &Path, root: &str) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path(state, root)).ok()?).ok()
}

pub(crate) fn load(state: &Path, root: &str, manifest: Option<&str>) -> BTreeMap<String, Vec<String>> {
    let Some(saved) = read(state, root) else { return BTreeMap::new() };
    if manifest.is_some() && saved["manifest"].as_str() != manifest {
        return BTreeMap::new();
    }
    let Some(map) = saved["holders"].as_object() else { return BTreeMap::new() };
    map.iter().map(|(id, list)| {
        let files = list.as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
        (id.clone(), files)
    }).collect()
}
