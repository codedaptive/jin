//! `way_finding`: the manifests cargo reads only to find its way through a workspace (spec s8, a learning run).

use checks::{outside_members, Check, RepoReader};

/// `checks::outside_members`: the `Cargo.toml` of each workspace member `check`'s package does not depend on, sorted.
/// The top `Cargo.toml` is never listed (it holds the workspace), nor is `Cargo.lock` (a pinning file, covered).
/// A check with no `Cargo.toml` holding a `[package]` at or above its file (one at the top of a virtual workspace)
/// gives an empty list; every other error is returned as its message.
pub(crate) fn way_finding(check: &Check, reader: &dyn RepoReader) -> Result<Vec<String>, String> {
    outside_members(check, reader).or_else(|e| {
        // Until checks' outside_members gives this empty list itself (Designer #4203); drop it once that is on develop.
        if !e.is_read_failure() && e.to_string().starts_with("no Cargo.toml with a [package] at or above ") {
            return Ok(Vec::new());
        }
        Err(e.to_string())
    })
}
