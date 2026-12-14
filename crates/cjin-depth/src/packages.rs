//! Local dependencies from Cargo metadata.
use super::{HashMap, Package, Value};
use std::path::PathBuf;
/// Every local package (no registry or git source) of the workspace metadata, by package id.
pub(super) fn local_packages(meta: &Value) -> HashMap<String, Package> {
    let mut local: HashMap<String, (String, bool, bool)> = HashMap::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        if !p["source"].is_null() {
            continue;
        }
        let kinds = |k: &str| {
            p["targets"].as_array().into_iter().flatten().any(|t| t["kind"].as_array().into_iter().flatten().any(|x| x == k))
        };
        local.insert(
            p["id"].as_str().unwrap_or_default().to_string(),
            (p["name"].as_str().unwrap_or_default().to_string(), kinds("lib") || kinds("rlib"), kinds("proc-macro")),
        );
    }
    let mut out = HashMap::new();
    for node in meta["resolve"]["nodes"].as_array().into_iter().flatten() {
        let id = node["id"].as_str().unwrap_or_default();
        let Some((name, has_lib, _)) = local.get(id) else { continue };
        let (mut normal, mut dev) = (Vec::new(), Vec::new());
        for dep in node["deps"].as_array().into_iter().flatten() {
            let pkg = dep["pkg"].as_str().unwrap_or_default();
            // A test can enable features on its own library with a path = "." dev-dependency.
            // That library is already the start of the path.
            if pkg == id {
                continue;
            }
            match local.get(pkg) {
                Some((_, _, false)) => {}
                _ => continue,
            }
            let kinds: Vec<&Value> = dep["dep_kinds"].as_array().into_iter().flatten().map(|k| &k["kind"]).collect();
            if kinds.iter().any(|k| k.is_null()) {
                normal.push(pkg.to_string());
            } else if kinds.iter().any(|k| *k == "dev") {
                dev.push(pkg.to_string());
            }
        }
        out.insert(id.to_string(), Package { name: name.clone(), has_lib: *has_lib, normal, dev });
    }
    out
}

/// The id of the package whose manifest is `manifest`.
pub(super) fn package_id(meta: &Value, manifest: &std::path::Path) -> Option<String> {
    meta["packages"]
        .as_array()?
        .iter()
        .find(|p| p["manifest_path"].as_str().map(PathBuf::from).as_deref() == Some(manifest))
        .and_then(|p| p["id"].as_str())
        .map(String::from)
}
