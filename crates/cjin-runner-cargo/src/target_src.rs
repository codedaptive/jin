use super::build_cargo::harness_kind;
use serde_json::Value;
use std::path::Path;

pub(super) fn target_src(targets: &[Value], top: &Path, kind: &str, name: &str) -> Option<String> {
    targets.iter()
        .find(|t| t["name"] == name && harness_kind(t) == Some(kind))
        .and_then(|t| t["src_path"].as_str())
        .and_then(|p| Path::new(p).strip_prefix(top).ok())
        .map(|p| p.to_string_lossy().replace('\\', "/"))
}
