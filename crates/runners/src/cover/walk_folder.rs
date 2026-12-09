//! `walk_folder`: every entry under a folder outside the repository, read from disk.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use ccvcslib::FileKindSettings;
use receipts::CoverEntry;

use super::is_jj_name::is_jj_name;
use super::nested_entries::nested_entries;
use super::read_entry::read_entry;

/// Every entry under `dir`, by its path relative to `dir` joined with `/`, sorted by path. A `.jj` entry of any type
/// (file, link or folder) is skipped, never read. Links are never followed: a link is its target. A file keys by its
/// exec bit and its bytes (an input outside the repository has no git id). A folder holding version control counts as
/// `nested_entries` gives it: the top of its own repository is one submodule entry with its commit and changes; a git
/// store (a bare repository, a jj workspace's store) is one submodule entry with its `HEAD` commit and no changes, its
/// contents never hashed; a jj workspace with no `.git` is read as `jj_workspace_entries` gives it. Any other folder
/// is walked into. Empty folders add nothing, as git counts none either. An error names the path relative to `dir`.
pub(crate) fn walk_folder(dir: &Path) -> Result<Vec<CoverEntry>, String> {
    let mut entries = Vec::new();
    walk(dir, "", &mut entries)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

/// Adds the entries under `dir`'s subfolder `rel` ("" for `dir` itself) to `entries`, skipping every `.jj` entry.
fn walk(dir: &Path, rel: &str, entries: &mut Vec<CoverEntry>) -> Result<(), String> {
    let shown = if rel.is_empty() { "." } else { rel };
    let cannot = |err: std::io::Error| format!("could not read {shown}: {err}");
    for child in std::fs::read_dir(dir.join(rel)).map_err(cannot)? {
        let name = child.map_err(cannot)?.file_name();
        let name = name.to_str().ok_or_else(|| format!("could not read {shown}: a name in it is not UTF-8"))?;
        if is_jj_name(name) {
            continue;
        }
        let path = if rel.is_empty() { name.to_owned() } else { format!("{rel}/{name}") };
        if !real_folder(&dir.join(&path)) {
            // A path gone from disk since the listing reads as None; walking it then fails naming it. An input outside
            // the repository has no index, so the disk answers its exec bit and its links.
            let settings = FileKindSettings { file_mode: true, symlinks: true };
            match read_entry(dir, &path, None, None, settings, None, None, false)? {
                Some(entry) => entries.push(entry),
                None => walk(dir, &path, entries)?,
            }
            continue;
        }
        match nested_entries(dir, &path)? {
            Some(inner) => entries.extend(inner),
            None => walk(dir, &path, entries)?,
        }
    }
    Ok(())
}

/// Whether `full` is a folder and not a link to one.
fn real_folder(full: &Path) -> bool {
    std::fs::symlink_metadata(full).is_ok_and(|meta| meta.is_dir())
}
