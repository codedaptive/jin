use serde_json::Value;
use std::path::Path;

pub(super) fn manifest_root(message: &Value, top: &Path) -> Result<Option<String>, String> {
    let Some(path) = message["manifest_path"].as_str() else { return Ok(None) };
    let manifest = crate::cargo_path(Path::new(path), plain_path::key)?;
    Ok(manifest.parent().and_then(|folder| folder.strip_prefix(top).ok())
        .map(|root| root.to_string_lossy().replace('\\', "/")))
}
