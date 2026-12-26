use crate::missing::missing;
use crate::{dirty_files::dirty_files, place::Place, state_of_mode, tracked::Tracked, tracked_files, untracked_files};
use cjin_repo::FileStates;
use cjin_runner::RunFault;
use std::collections::BTreeMap;
use std::path::Path;

pub(super) fn file_states(top: &Path) -> Result<FileStates, RunFault> {
    let tracked = tracked_files(top)?;
    let dirty = dirty_files(top)?;
    let mut states = BTreeMap::new();
    for Tracked { path, mode, id, place } in tracked {
        let state = match place {
            Place::Missing => cjin_rows::ABSENT.to_string(),
            Place::CheckedOut if dirty.contains(&path) || mode == "120000" => worktree(top, &path, &mode, &id),
            Place::CheckedOut | Place::LeftOut => state_of_mode(&mode, &id),
        };
        states.insert(path, state);
    }
    for path in untracked_files(top)? {
        if !path.ends_with('/') {
            let state = worktree(top, &path, "100644", "");
            states.insert(path, state);
        }
    }
    Ok(FileStates(states))
}

pub(super) fn file_states_at(top: &Path, rev: &str) -> Result<FileStates, RunFault> {
    let lines = super::git_records(top, &["ls-tree", "-r", "-z", "--full-tree", &format!("{rev}^{{tree}}")])
        .map_err(|e| crate::file_states_error::file_states_error(rev, e))?;
    let mut states = BTreeMap::new();
    for line in lines {
        let Some((meta, path)) = line.split_once('\t') else { continue };
        let fields: Vec<&str> = meta.split(' ').collect();
        let [mode, _, oid] = fields[..] else { continue };
        states.insert(path.to_string(), state_of_mode(mode, oid));
    }
    Ok(FileStates(states))
}

fn worktree(top: &Path, path: &str, mode: &str, id: &str) -> String {
    use read_regular::{read_regular, PathRead};
    let full = top.join(path);
    let meta = match std::fs::symlink_metadata(&full) {
        Ok(meta) => meta,
        Err(e) => return failed(&e),
    };
    if meta.is_symlink() {
        return link(&full);
    }
    match read_regular(&full) {
        PathRead::Bytes { bytes, .. } if executable(&meta, mode) => format!("{}+x", cjin_rows::blob_id(&bytes)),
        PathRead::Bytes { bytes, .. } => cjin_rows::blob_id(&bytes),
        PathRead::Directory => state_of_mode(mode, id),
        PathRead::Special | PathRead::Unreadable => cjin_rows::UNREADABLE.to_string(),
        PathRead::Absent => cjin_rows::ABSENT.to_string(),
    }
}

fn link(full: &Path) -> String {
    let Ok(target) = std::fs::read_link(full) else { return cjin_rows::UNREADABLE.to_string() };
    match std::fs::metadata(full) {
        Ok(meta) if never_read(&meta.file_type()) => cjin_rows::UNREADABLE.to_string(),
        Err(e) if !missing(&e) => cjin_rows::UNREADABLE.to_string(),
        _ => format!("{}@", cjin_rows::blob_id(target.to_string_lossy().as_bytes())),
    }
}

fn failed(error: &std::io::Error) -> String {
    if missing(error) { cjin_rows::ABSENT } else { cjin_rows::UNREADABLE }.to_string()
}

#[cfg(unix)]
fn never_read(ft: &std::fs::FileType) -> bool {
    use std::os::unix::fs::FileTypeExt;
    ft.is_fifo() || ft.is_socket() || ft.is_char_device() || ft.is_block_device()
}

#[cfg(not(unix))]
fn never_read(_: &std::fs::FileType) -> bool {
    false
}

#[cfg(unix)]
fn executable(meta: &std::fs::Metadata, _: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn executable(_: &std::fs::Metadata, mode: &str) -> bool {
    mode == "100755"
}
