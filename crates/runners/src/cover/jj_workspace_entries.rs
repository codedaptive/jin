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
/// are never followed: a link is its target. A file keys by its exec bit and its bytes, as `walk_folder` keys one.
/// Outside ignored folders, a folder holding version control counts as `nested_entries` gives it, as in
/// `walk_folder`: a checkout by its commit and changes, a git store by its `HEAD` commit, a jj workspace with no
/// `.git` by its own entries; git is started only for a folder that holds a `.git` entry or looks like a store. Any
/// other folder is walked into, and empty folders add nothing. An ignored folder in which `@` holds nothing is skipped
/// whole; in one where `@` holds something, only the files `@` holds count, a sub-folder is entered only when `@` holds
/// something under it, and no folder there is asked for version control, so a checkout or git store under an ignored
/// folder counts for nothing. An error names the path relative to `dir`.
pub(crate) fn jj_workspace_entries(dir: &Path) -> Result<Vec<CoverEntry>, String> {
    let mut entries = Vec::new();
    walk(dir, "", &left_out(dir), false, &mut entries)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

/// What the `.gitignore` files under a workspace keep out, by path relative to it joined with `/`.
#[derive(Default)]
struct LeftOut {
    /// The ignored files `@` does not hold.
    files: HashSet<String>,
    /// The topmost ignored folders.
    folders: HashSet<String>,
    /// The paths `@` holds; read only when something is ignored.
    held: Vec<String>,
}

impl LeftOut {
    /// Whether `@` holds `path` itself or anything under it.
    fn holds(&self, path: &str) -> bool {
        self.held.iter().any(|held| held == path || held.strip_prefix(path).is_some_and(|rest| rest.starts_with('/')))
    }
}

/// The files and topmost folders under `dir`, `.jj` entries left aside, that its `.gitignore` files ignore, the files
/// `@` holds taken out, and `@`'s list. jj is not started when nothing is ignored. Where the ignore files or jj cannot
/// answer (an unreadable `.gitignore`, a jj that cannot run or fails, a list that is not UTF-8), nothing is left out
/// and every entry the walk reaches counts: that costs a rerun and never gives a wrong answer, where an error read as
/// "everything ignored" would.
fn left_out(dir: &Path) -> LeftOut {
    let vcs = GitVcs::default();
    let (Ok(files), Ok(folders)) = (vcs.folder_ignored_files(dir), vcs.folder_ignored_folders(dir)) else {
        return LeftOut::default();
    };
    let mut left = LeftOut {
        files: files.iter().map(|path| slash_path(path)).collect(),
        folders: folders.iter().map(|path| slash_path(path)).collect(),
        held: Vec::new(),
    };
    if left.files.is_empty() && left.folders.is_empty() {
        return left;
    }
    let Ok(Ok(held)) = jj_read(dir, &["file", "list", "-r", "@"]).map(String::from_utf8) else {
        return LeftOut::default();
    };
    left.held = held.lines().filter(|line| !line.is_empty()).map(str::to_owned).collect();
    for path in &left.held {
        left.files.remove(path);
    }
    left
}

/// `path`'s components joined with `/`.
fn slash_path(path: &Path) -> String {
    path.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

/// Adds the entries under `dir`'s subfolder `rel` ("" for `dir` itself) to `entries`, skipping every `.jj` entry of
/// any type and the files in `left` before reading them. `inside` says `rel` is in an ignored folder: there, and in an
/// ignored folder itself, only what `@` holds is read, and `nested_entries` is never asked. The `.jj` skip is the
/// walk's own, so it holds when `left` is empty because the ignore files or jj could not answer.
fn walk(dir: &Path, rel: &str, left: &LeftOut, inside: bool, entries: &mut Vec<CoverEntry>) -> Result<(), String> {
    let shown = if rel.is_empty() { "." } else { rel };
    let cannot = |err: std::io::Error| format!("could not read {shown}: {err}");
    for child in std::fs::read_dir(dir.join(rel)).map_err(cannot)? {
        let name = child.map_err(cannot)?.file_name();
        let name = name.to_str().ok_or_else(|| format!("could not read {shown}: a name in it is not UTF-8"))?;
        if is_jj_name(name) {
            continue;
        }
        let path = if rel.is_empty() { name.to_owned() } else { format!("{rel}/{name}") };
        let ignored = inside || left.folders.contains(&path);
        if left.files.contains(&path) || (ignored && !left.holds(&path)) {
            continue;
        }
        if let Some(content) = entry_content(&dir.join(&path)).map_err(|err| format!("could not read {path}: {err}"))? {
            entries.push(CoverEntry { path, content });
            continue;
        }
        if ignored {
            walk(dir, &path, left, true, entries)?;
            continue;
        }
        match nested_entries(dir, &path)? {
            Some(inner) => entries.extend(inner),
            None => walk(dir, &path, left, false, entries)?,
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
