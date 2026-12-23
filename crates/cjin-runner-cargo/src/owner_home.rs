use super::package_of::package_of;
use serde_json::Value;
use std::path::Path;

pub(super) fn owner_home(meta: &Value, manifest: &Path) -> Option<String> {
    let (_, id) = package_of(meta, manifest)?;
    Some(id.to_owned())
}

#[cfg(test)]
#[path = "owner_home_tests.rs"]
mod tests;
