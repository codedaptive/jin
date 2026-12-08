//! `jj_workspace_entries`: every entry of a jj workspace git cannot see, read from disk with no git.
//!
//! It reads the disk, so it has no unit tests; tests/run_check/outside_state.rs proves it.

use std::path::Path;

use receipts::{CoverEntry, EntryContent};

use super::disk_executable::disk_executable;
use super::file_content::file_content;
use super::link_target_bytes::link_target_bytes;

/// Every entry under `dir` except its top `.jj`, by its path relative to `dir` joined with `/`, sorted by path, as
/// it stands on disk. Git is never started and its top `.jj` is never read, so no store inside it is looked for: jj
/// keeps its own store there. Links are never followed: a link is its target. A file keys by its exec bit and its
/// bytes, as `walk_folder` keys one; a folder is walked into, and empty folders add nothing. Files git would ignore
/// count too, as nothing here reads an ignore file. An error names the path relative to `dir`.
pub(crate) fn jj_workspace_entries(dir: &Path) -> Result<Vec<CoverEntry>, String> {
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
        if rel.is_empty() && name == ".jj" {
            continue;
        }
        let path = if rel.is_empty() { name.to_owned() } else { format!("{rel}/{name}") };
        match entry_content(&dir.join(&path)).map_err(|err| format!("could not read {path}: {err}"))? {
            Some(content) => entries.push(CoverEntry { path, content }),
            None => walk(dir, &path, entries)?,
        }
    }
    Ok(())
}

/// The content of the link or file at `full`, or `None` for a folder.
fn entry_content(full: &Path) -> Result<Option<EntryContent>, String> {
    let meta = std::fs::symlink_metadata(full).map_err(|err| err.to_string())?;
    if meta.file_type().is_symlink() {
        let target = link_target_bytes(&std::fs::read_link(full).map_err(|err| err.to_string())?)
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .ok_or_else(|| "its link target is not UTF-8".to_owned())?;
        return Ok(Some(EntryContent::Link { target }));
    }
    if meta.is_dir() {
        return Ok(None);
    }
    let bytes = || std::fs::read(full).map_err(|err| err.to_string());
    file_content(bytes, disk_executable(&meta), None, None).map(Some)
}
