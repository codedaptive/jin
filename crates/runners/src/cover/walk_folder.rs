//! `walk_folder`: every entry under a folder outside the repository, read from disk.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use receipts::{CoverEntry, EntryContent};

use super::is_jj_workspace::is_jj_workspace;
use super::jj_workspace_entries::jj_workspace_entries;
use super::read_entry::read_entry;
use super::store_commit::store_commit;

/// Every entry under `dir`, by its path relative to `dir` joined with `/`, sorted by path. Links are never followed: a
/// link is its target. A file keys by its exec bit and its bytes (an input outside the repository has no git id);
/// a folder that is the top of its own repository is one submodule entry with its commit and changes; a folder that is
/// a git store (a bare repository, a jj workspace's store, as `store_commit` judges it) is one submodule entry with
/// its `HEAD` commit and no changes, its contents never hashed; a jj workspace with no `.git` (`is_jj_workspace`) is
/// read with no git, the entries outside any `.jj` folder that its `.gitignore` files do not ignore, plus every file
/// `@` holds, as `jj_workspace_entries` gives them; a plain folder is walked into. Empty folders add nothing, as git
/// counts none either. An error names the path relative to `dir`.
pub(crate) fn walk_folder(dir: &Path) -> Result<Vec<CoverEntry>, String> {
    let mut entries = Vec::new();
    walk(dir, "", &mut entries)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

/// Adds the entries under `dir`'s subfolder `rel` ("" for `dir` itself) to `entries`.
fn walk(dir: &Path, rel: &str, entries: &mut Vec<CoverEntry>) -> Result<(), String> {
    let shown = if rel.is_empty() { "." } else { rel };
    let cannot = |err: std::io::Error| format!("could not read {shown}: {err}");
    for child in std::fs::read_dir(dir.join(rel)).map_err(cannot)? {
        let name = child.map_err(cannot)?.file_name();
        let name = name.to_str().ok_or_else(|| format!("could not read {shown}: a name in it is not UTF-8"))?;
        let path = if rel.is_empty() { name.to_owned() } else { format!("{rel}/{name}") };
        let full = dir.join(&path);
        if real_folder(&full) && is_jj_workspace(&full) {
            let inner = jj_workspace_entries(&full).map_err(|err| format!("could not read {path}: {err}"))?;
            let prefixed = |entry: CoverEntry| CoverEntry { path: format!("{path}/{}", entry.path), ..entry };
            entries.extend(inner.into_iter().map(prefixed));
            continue;
        }
        if let Some(commit) = store(&full).map_err(|err| format!("could not read {path}: {err}"))? {
            entries.push(CoverEntry { path, content: EntryContent::Submodule { commit, uncommitted: Vec::new() } });
            continue;
        }
        match read_entry(dir, &path, None, None, None, None, false)? {
            Some(entry) => entries.push(entry),
            None => walk(dir, &path, entries)?,
        }
    }
    Ok(())
}

/// The `HEAD` commit of the git store at `full`, or `None` when it is a link or no git store.
fn store(full: &Path) -> Result<Option<String>, String> {
    if real_folder(full) {
        store_commit(full)
    } else {
        Ok(None)
    }
}

/// Whether `full` is a folder and not a link to one.
fn real_folder(full: &Path) -> bool {
    std::fs::symlink_metadata(full).is_ok_and(|meta| meta.is_dir())
}
