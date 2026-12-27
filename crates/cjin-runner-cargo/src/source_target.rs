use super::build_cargo::harness_kind;
use serde_json::Value;
use std::path::Path;

pub(super) fn source_target(targets: &[Value], top: &Path, source: &str) -> Option<(&'static str, String)> {
    let mut matches = targets.iter().filter_map(|target| {
        let kind = harness_kind(target)?;
        let path = Path::new(target["src_path"].as_str()?).strip_prefix(top).ok()?;
        (path.to_string_lossy().replace('\\', "/") == source).then_some((kind, target))
    });
    let (kind, target) = matches.next()?;
    if matches.next().is_some() { return None; }
    Some((kind, target["name"].as_str()?.to_owned()))
}
