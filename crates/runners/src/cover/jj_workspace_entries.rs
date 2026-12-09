//! `jj_workspace_entries`: the entries of a jj workspace git cannot see, read from disk.
//!
//! It reads the disk and starts jj, and git for a checkout or git store inside, so it has no unit tests;
//! tests/run_check/outside_state.rs proves it.

use std::collections::HashSet;
use std::path::Path;

use ccvcslib::{GitVcs, Vcs};
use receipts::{CoverEntry, EntryContent};

use super::disk_executable::disk_executable;
use super::file_content::file_content;
use super::is_jj_name::is_jj_name;
use super::jj_read::jj_read;
use super::link_target_bytes::link_target_bytes;
use super::nested_entries::nested_entries;

/// Every entry under `dir` that is not a `.jj` entry or inside one, at any depth, and that its `.gitignore` files do
/// not ignore, plus every file jj's `@` holds even where a `.gitignore` matches it, by its path relative to `dir`
/// joined with `/`, sorted by path, as it stands on disk. ccvcslib reads the `.gitignore` files itself, and jj is
/// asked read-only for `@`'s list. The walk skips a `.jj` entry of any type (file, link or folder), the rule
/// ccvcslib's ignored-file list keeps too, so no store inside one is looked for: jj keeps its own store there. Links
/// are never followed: a link is its target. A file keys by its exec bit and its bytes, as `walk_folder` keys one. A
/// folder holding version control counts as `nested_entries` gives it, as in `walk_folder`: a checkout by its commit
/// and changes, a git store by its `HEAD` commit, a jj workspace with no `.git` by its own entries; git is started
/// only for a folder that holds a `.git` entry or looks like a store. Any other folder is walked into, and empty
/// folders add nothing. An error names the path relative to `dir`.
pub(crate) fn jj_workspace_entries(dir: &Path) -> Result<Vec<CoverEntry>, String> {
    let mut entries = Vec::new();
    walk(dir, "", &left_out(dir), &mut entries)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

/// The files under `dir`, `.jj` entries left aside, that its `.gitignore` files ignore and `@` does not hold, by path
/// relative to `dir` joined with `/`. jj is not started when nothing is ignored. Where the ignore files or jj cannot
/// answer (an unreadable `.gitignore`, a jj that cannot run or fails, a list that is not UTF-8), the set is empty and
/// every file the walk reaches counts: that costs a rerun and never gives a wrong answer, where an error read
/// as "everything ignored" would.
fn left_out(dir: &Path) -> HashSet<String> {
    let Ok(ignored) = GitVcs::default().folder_ignored_files(dir) else {
        return HashSet::new();
    };
    let mut left: HashSet<String> = ignored
        .iter()
        .map(|path| path.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
        .collect();
    if left.is_empty() {
        return left;
    }
    let held = match jj_read(dir, &["file", "list", "-r", "@"]).map(String::from_utf8) {
        Ok(Ok(held)) => held,
        _ => return HashSet::new(),
    };
    for path in held.lines().filter(|line| !line.is_empty()) {
        left.remove(path);
    }
    left
}

/// Adds the entries under `dir`'s subfolder `rel` ("" for `dir` itself) to `entries`, skipping every `.jj` entry of
/// any type and the files in `left` before reading them. The `.jj` skip is the walk's own, so it holds when `left` is
/// empty because the ignore files or jj could not answer.
fn walk(dir: &Path, rel: &str, left: &HashSet<String>, entries: &mut Vec<CoverEntry>) -> Result<(), String> {
    let shown = if rel.is_empty() { "." } else { rel };
    let cannot = |err: std::io::Error| format!("could not read {shown}: {err}");
    for child in std::fs::read_dir(dir.join(rel)).map_err(cannot)? {
        let name = child.map_err(cannot)?.file_name();
        let name = name.to_str().ok_or_else(|| format!("could not read {shown}: a name in it is not UTF-8"))?;
        if is_jj_name(name) {
            continue;
        }
        let path = if rel.is_empty() { name.to_owned() } else { format!("{rel}/{name}") };
        if left.contains(&path) {
            continue;
        }
        if let Some(content) = entry_content(&dir.join(&path)).map_err(|err| format!("could not read {path}: {err}"))? {
            entries.push(CoverEntry { path, content });
            continue;
        }
        match nested_entries(dir, &path)? {
            Some(inner) => entries.extend(inner),
            None => walk(dir, &path, left, entries)?,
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
