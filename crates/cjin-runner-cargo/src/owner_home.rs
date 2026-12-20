use super::package_of::package_of;
use serde_json::Value;
use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum OwnerHome {
    Member,
    Dependency(String),
}

impl OwnerHome {
    pub(super) fn in_meta(meta: &Value, manifest: &Path) -> Option<Self> {
        let (_, id) = package_of(meta, manifest)?;
        if meta["workspace_members"].as_array().is_some_and(|members| members.iter().any(|m| m == id)) {
            Some(Self::Member)
        } else {
            Some(Self::Dependency(id.to_owned()))
        }
    }
}

#[cfg(test)]
#[path = "owner_home_tests.rs"]
mod tests;
