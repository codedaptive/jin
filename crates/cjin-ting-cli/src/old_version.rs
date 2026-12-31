use crate::too_old::too_old;
use serde_json::Value;

pub(crate) fn old_version(stdout: &str) -> Option<String> {
    let status: Value = serde_json::from_str(stdout).ok()?;
    let version = status.get("version")?.as_str()?;
    (too_old(version) == Some(true)).then(|| version.to_string())
}
