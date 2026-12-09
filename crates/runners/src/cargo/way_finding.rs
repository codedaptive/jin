//! `way_finding`: the manifests cargo reads only to find its way through a workspace (spec s8, a learning run).

use checks::{outside_members, Check, RepoReader};

/// `checks::outside_members`: the `Cargo.toml` of each workspace member `check`'s package does not depend on, sorted.
/// The top `Cargo.toml` is never listed (it holds the workspace), nor is `Cargo.lock` (a pinning file, covered).
/// A check at the top of a virtual workspace gets an empty list from `outside_members` itself; every error is
/// returned as its message.
pub(crate) fn way_finding(check: &Check, reader: &dyn RepoReader) -> Result<Vec<String>, String> {
    outside_members(check, reader).map_err(|e| e.to_string())
}
