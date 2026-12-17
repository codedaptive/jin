//! The state of every file git sees in a worktree.
use ccvcslib::{GitVcs, RevisionEntryKind, Vcs, WorkTreeState};
use cjin_repo::FileStates;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The worktree at `top` as `FileStates`: each index entry's id (its lowest stage for an unmerged path), replaced by
/// the id of the worktree's bytes for a file git lists as changed; a file a sparse checkout leaves out keeps its
/// index entry's id; a tracked file deleted from the worktree is `-`; a new file git does not ignore holds the id of
/// its bytes. Err naming the file when one git lists cannot be read, or a checked-out link, changed or clean, whose
/// target cannot be read or does not exist: such a file is never taken as absent.
pub(super) fn file_states(top: &Path) -> Result<FileStates, String> {
    let vcs = GitVcs::default();
    let mut index: BTreeMap<String, (RevisionEntryKind, String)> = BTreeMap::new();
    for entry in vcs.index_entries(top).map_err(|e| format!("index entries: {e}"))? {
        index.entry(slashed(&entry.path)).or_insert((entry.kind, entry.id.0));
    }
    let dirty: BTreeSet<String> = vcs.dirty_paths(top).map_err(|e| format!("changed files: {e}"))?.into_iter().collect();
    let mut states = BTreeMap::new();
    for entry in vcs.tracked_entries(top).map_err(|e| format!("tracked files: {e}"))? {
        let path = slashed(&entry.path);
        let Some((kind, id)) = index.get(&path) else { continue };
        let state = match entry.state {
            WorkTreeState::LeftOut => indexed(kind, id),
            WorkTreeState::Missing => cjin_rows::ABSENT.to_string(),
            WorkTreeState::CheckedOut if dirty.contains(&path) || matches!(kind, RevisionEntryKind::Link) => worktree(top, &path, kind, id)?,
            WorkTreeState::CheckedOut => indexed(kind, id),
        };
        states.insert(path, state);
    }
    for path in vcs.untracked_entries(top).map_err(|e| format!("untracked files: {e}"))? {
        let path = slashed(&path);
        if !path.ends_with('/') {
            let state = worktree(top, &path, &RevisionEntryKind::File, "")?;
            states.insert(path, state);
        }
    }
    Ok(FileStates(states))
}

/// The files of revision `rev` as `FileStates`: each blob's id with `+x` for an executable, `@` for a link and `/`
/// for a nested repository, as `file_states` writes them. Err naming `rev` when it is not a revision of the
/// repository at `top`.
pub(super) fn file_states_at(top: &Path, rev: &str) -> Result<FileStates, String> {
    let lines = super::git_records(top, &["ls-tree", "-r", "-z", "--full-tree", &format!("{rev}^{{tree}}")])
        .map_err(|e| format!("{rev} is not a revision here ({e})."))?;
    let mut states = BTreeMap::new();
    for line in lines {
        let Some((meta, path)) = line.split_once('\t') else { continue };
        let fields: Vec<&str> = meta.split(' ').collect();
        let [mode, _, oid] = fields[..] else { continue };
        let state = match mode {
            "100755" => format!("{oid}+x"),
            "120000" => format!("{oid}@"),
            "160000" => format!("{oid}/"),
            _ => oid.to_string(),
        };
        states.insert(path.to_string(), state);
    }
    Ok(FileStates(states))
}

fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn indexed(kind: &RevisionEntryKind, id: &str) -> String {
    match kind {
        RevisionEntryKind::ExecutableFile => format!("{id}+x"),
        RevisionEntryKind::Link => format!("{id}@"),
        RevisionEntryKind::NestedRepository => format!("{id}/"),
        _ => id.to_string(),
    }
}

/// The state of the worktree's `path`: the blob id of a file's bytes (`+x` when executable) or of a link's target
/// (`@`); a nested repository keeps its index id; `-` when nothing is there. Err when the file or the link's target
/// cannot be read, or the link's target does not exist.
fn worktree(top: &Path, path: &str, kind: &RevisionEntryKind, id: &str) -> Result<String, String> {
    let full = top.join(path);
    let meta = match std::fs::symlink_metadata(&full) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(cjin_rows::ABSENT.to_string()),
        Err(e) => return Err(format!("{path} cannot be read: {e}")),
    };
    if meta.file_type().is_symlink() {
        let target = std::fs::read_link(&full).map_err(|e| format!("{path} is a link whose target cannot be read: {e}"))?;
        if let Err(e) = std::fs::metadata(&full) {
            return Err(format!("{path} is a link to {}, which cannot be reached: {e}", target.display()));
        }
        return Ok(format!("{}@", cjin_rows::blob_id(target.to_string_lossy().as_bytes())));
    }
    if meta.is_dir() {
        return Ok(indexed(kind, id));
    }
    let bytes = std::fs::read(&full).map_err(|e| format!("{path} cannot be read: {e}"))?;
    let blob = cjin_rows::blob_id(&bytes);
    Ok(if executable(&meta, kind) { format!("{blob}+x") } else { blob })
}

#[cfg(unix)]
fn executable(meta: &std::fs::Metadata, _: &RevisionEntryKind) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn executable(_: &std::fs::Metadata, kind: &RevisionEntryKind) -> bool {
    matches!(kind, RevisionEntryKind::ExecutableFile)
}
