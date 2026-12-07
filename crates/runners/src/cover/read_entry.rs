//! `read_entry`: one listed path of a folder, read from disk.
//!
//! It reads real files and starts git for a directory (a submodule, a nested repository or neither), so it has no
//! unit tests; tests/run_check proves it on unix.

use std::io::ErrorKind;
use std::path::Path;

use ccvcslib::RevisionEntryKind;
use receipts::{CoverEntry, EntryContent};

use super::disk_executable::disk_executable;
use super::file_content::file_content;
use super::keeps_bytes::keeps_bytes;
use super::link_target_bytes::link_target_bytes;
use super::nested_repository::nested_repository;
use super::own_top::own_top;
use super::submodule_content::submodule_content;

/// The entry at `path` under `repo_root` (its path without the trailing `/` git lists a nested repository with),
/// as it stands on disk now (or, for a left-out path whose file is not on disk, the entry the folder holds for it: the
/// index entry in a git folder, the blob in `@` in a jj workspace): a link by its target
/// (off unix with `\` turned to `/`), a file by its executable bit and: `id`, the object id `git add` would store for
/// it, when given, with empty bytes; else, with `stream`, the SHA-1 blob id of its bytes, streamed from the file and
/// never held, with empty bytes; else its bytes. On unix
/// the exec bit comes from disk; off unix a file's exec bit comes from `kind`, its index kind (`None`
/// when untracked), and a file whose index kind is a link (a link checked out as a plain file) keys as that link
/// with its bytes as the target. A directory that is the
/// top of its own repository (`own_top`) is read by its commit and uncommitted changes: a declared one (with a `pin`,
/// the commit its gitlink holds in the index) as a submodule's checkout, an error when it has no commit; any other
/// (an untracked nested repository, or a tracked file replaced by one) by `nested_repository`, with an empty commit
/// when it has none. A declared directory that is not its own top is a submodule not checked out (or a plain folder
/// that replaced a gitlink); git run there would answer for the enclosing repository, whose commit and changes would
/// then key this folder. When it is empty it keys by its pin with no changes, as receipts' reader of a commit's tree
/// keys a gitlink, so a repository with optional submodules still runs its checks. When it holds anything (files, an
/// empty `.git`) it is an error naming the fix (a broken gitfile fails earlier, in `own_top`, with git's own
/// message): its files are content a run can read and git lists
/// none of them, so keying by the pin would answer for code the hash did not see ("could not finish" is never a
/// pass). Any other directory that is not its own top (a plain folder that replaced a tracked file) is `None`: git
/// lists its files one by one, and they key as files. A path that is not on disk is `None` (a tracked file deleted
/// from the folder is not code), except two: a declared one, a submodule whose folder is absent, is not checked out
/// and keys by its pin with no changes like an empty folder; and one with `left_out`, the content the folder's commit
/// or index holds for a path the folder's sparse patterns leave out (git's skip-worktree, or outside a jj workspace's
/// patterns), keys by that content, as a full checkout would. A left-out path that is on disk is read from disk like
/// any other. A link, a directory and left-out content take nothing from `id` or `stream`: only a plain file read from
/// disk does. A file keyed by an id whose path `keeps_bytes` (a `Cargo.toml`) also holds its bytes beside that id.
pub(crate) fn read_entry(
    repo_root: &Path,
    path: &str,
    pin: Option<&str>,
    kind: Option<RevisionEntryKind>,
    left_out: Option<EntryContent>,
    id: Option<String>,
    stream: bool,
) -> Result<Option<CoverEntry>, String> {
    let path = path.strip_suffix('/').unwrap_or(path);
    let full = repo_root.join(path);
    let cannot = |err: &dyn std::fmt::Display| format!("could not read {path}: {err}");
    let meta = match std::fs::symlink_metadata(&full) {
        Ok(meta) => meta,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            let pinned = pin.map(|pin| EntryContent::Submodule { commit: pin.to_owned(), uncommitted: Vec::new() });
            return Ok(pinned.or(left_out).map(|content| CoverEntry { path: path.to_owned(), content }));
        }
        Err(err) => return Err(cannot(&err)),
    };
    let content = if meta.file_type().is_symlink() {
        let target = link_target_bytes(&std::fs::read_link(&full).map_err(|err| cannot(&err))?)
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .ok_or_else(|| cannot(&"its link target is not UTF-8"))?;
        EntryContent::Link { target }
    } else if meta.is_dir() {
        let read = match (pin, own_top(&full).map_err(|err| cannot(&err))?) {
            (Some(_), true) => submodule_content(&full),
            (Some(pin), false) => not_checked_out(&full, path, pin),
            (None, true) => nested_repository(&full),
            (None, false) => return Ok(None),
        };
        let (commit, uncommitted) = read.map_err(|err| cannot(&err))?;
        EntryContent::Submodule { commit, uncommitted }
    } else {
        // Off unix, a file whose index kind is a link keys as that link by its bytes; `file_content` ignores any id.
        let link = disk_executable(&meta).is_none() && matches!(kind, Some(RevisionEntryKind::Link));
        let id = match id {
            None if stream && !link => Some(streamed_id(&full).map_err(|err| cannot(&err))?),
            id => id,
        };
        let bytes = || std::fs::read(&full).map_err(|err| err.to_string());
        match file_content(bytes, disk_executable(&meta), kind, id).map_err(|err| cannot(&err))? {
            EntryContent::File { executable, id: Some(id), .. } if keeps_bytes(path) => {
                EntryContent::file_with_id(executable, std::fs::read(&full).map_err(|err| cannot(&err))?, id)
            }
            content => content,
        }
    };
    Ok(Some(CoverEntry { path: path.to_owned(), content }))
}

/// The SHA-1 git blob id of the file at `full`, its bytes streamed through the hasher and never held whole; a file
/// whose length changes while it is read is an error.
fn streamed_id(full: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(full)?;
    let len = file.metadata()?.len();
    receipts::blob_id_from_reader(&mut file, len)
}

/// A declared submodule's folder that is not a checkout: its pin with no changes when the folder is empty, else an
/// error naming the fix.
fn not_checked_out(dir: &Path, path: &str, pin: &str) -> Result<(String, Vec<u8>), String> {
    let first = std::fs::read_dir(dir).and_then(|mut entries| entries.next().transpose());
    match first.map_err(|err| err.to_string())? {
        None => Ok((pin.to_owned(), Vec::new())),
        Some(_) => Err(format!(
            "the submodule's folder holds files but is not a checkout: run `git submodule update --init {path}`, or \
             empty the folder"
        )),
    }
}
