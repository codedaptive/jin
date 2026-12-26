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
            Place::Missing => worktree(top, &path, &mode, &id),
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
    if let Ok(target) = std::fs::read_link(&full) {
        return link(&full, &target);
    }
    match read_regular(&full) {
        PathRead::Bytes { bytes, executable } if executable || committed_exec(mode) => {
            format!("{}+x", cjin_rows::blob_id(&bytes))
        }
        PathRead::Bytes { bytes, .. } => cjin_rows::blob_id(&bytes),
        PathRead::Directory if mode == "160000" => state_of_mode(mode, id),
        PathRead::Directory | PathRead::Special | PathRead::Unreadable => cjin_rows::UNREADABLE.to_string(),
        PathRead::Absent => cjin_rows::ABSENT.to_string(),
    }
}

fn link(full: &Path, target: &Path) -> String {
    use read_regular::{look, PathKind};
    match look(full) {
        PathKind::Special | PathKind::Unreadable => cjin_rows::UNREADABLE.to_string(),
        PathKind::Regular { .. } | PathKind::Directory | PathKind::Absent => {
            format!("{}@", cjin_rows::blob_id(target.to_string_lossy().as_bytes()))
        }
    }
}

#[cfg(unix)]
fn committed_exec(_: &str) -> bool {
    false
}

#[cfg(not(unix))]
fn committed_exec(mode: &str) -> bool {
    mode == "100755"
}
