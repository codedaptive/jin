//! `LeftOut`: what the `.gitignore` files under a jj workspace keep out of its walk.
//!
//! It is named `_type` because `jj_workspace_entries.rs` holds the function `left_out` that builds it.

use std::collections::HashSet;

/// What the `.gitignore` files under a workspace keep out, by path relative to it joined with `/`.
#[derive(Default)]
pub(crate) struct LeftOut {
    /// The ignored files `@` does not hold.
    pub(crate) files: HashSet<String>,
    /// The topmost ignored folders.
    pub(crate) folders: HashSet<String>,
    /// The paths `@` holds; read only when something is ignored.
    pub(crate) held: Vec<String>,
}
