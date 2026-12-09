//! `nested_entries`: the entries a version-control folder inside an outside input counts as (spec s8).
//!
//! It starts git, so it has no unit tests; tests/run_check/outside_state.rs proves it.

use std::path::Path;

use receipts::{CoverEntry, EntryContent};

use super::folder_kind::folder_kind;
use super::folder_kind_type::FolderKind;
use super::jj_workspace_entries::jj_workspace_entries;

/// The entries the folder at `path` under `dir` counts as when it holds version control, or `None` for a plain folder
/// the caller walks into, by its `folder_kind`. `path` is relative to `dir`, joined with `/`, and names a folder, not
/// a link to one. A folder with a `.jj` component in `path` is no entries, never read; both callers (`walk_folder`,
/// `jj_workspace_entries`) skip a `.jj` entry before calling, so that answer is only for a caller that passes one. A
/// jj workspace with no `.git` is its `jj_workspace_entries`, each path prefixed with `path/`. A git store is one
/// submodule entry with its `HEAD` commit and no changes, its contents never hashed; the top of its own repository is
/// one submodule entry with its commit and changes. An error names `path`.
pub(crate) fn nested_entries(dir: &Path, path: &str) -> Result<Option<Vec<CoverEntry>>, String> {
    let full = dir.join(path);
    let cannot = |err: String| format!("could not read {path}: {err}");
    let submodule = |commit: String, uncommitted: Vec<u8>| {
        Some(vec![CoverEntry { path: path.to_owned(), content: EntryContent::Submodule { commit, uncommitted } }])
    };
    Ok(match folder_kind(&full, dir).map_err(cannot)? {
        FolderKind::JjFolder => Some(Vec::new()),
        FolderKind::JjWorkspace => {
            let prefixed = |entry: CoverEntry| CoverEntry { path: format!("{path}/{}", entry.path), ..entry };
            Some(jj_workspace_entries(&full).map_err(cannot)?.into_iter().map(prefixed).collect())
        }
        FolderKind::Store { commit } => submodule(commit, Vec::new()),
        FolderKind::Checkout { commit, changes } => submodule(commit, changes),
        FolderKind::Plain => None,
    })
}
