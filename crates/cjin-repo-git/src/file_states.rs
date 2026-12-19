use crate::{dirty_files::dirty_files, place::Place, state_of_mode::state_of_mode, tracked::Tracked};
use crate::{tracked_files, untracked_files};
use cjin_repo::FileStates;
use std::collections::BTreeMap;
use std::path::Path;

pub(super) fn file_states(top: &Path) -> Result<FileStates, String> {
    let tracked = tracked_files(top)?;
    let dirty = dirty_files(top)?;
    let mut states = BTreeMap::new();
    for Tracked { path, mode, id, place } in tracked {
        let state = match place {
            Place::Missing => cjin_rows::ABSENT.to_string(),
            Place::CheckedOut if dirty.contains(&path) || mode == "120000" => worktree(top, &path, &mode, &id)?,
            Place::LeftOut | Place::CheckedOut => state_of_mode(&mode, &id),
        };
        states.insert(path, state);
    }
    for path in untracked_files(top)? {
        if !path.ends_with('/') {
            let state = worktree(top, &path, "100644", "")?;
            states.insert(path, state);
        }
    }
    Ok(FileStates(states))
}

pub(super) fn file_states_at(top: &Path, rev: &str) -> Result<FileStates, String> {
    let lines = super::git_records(top, &["ls-tree", "-r", "-z", "--full-tree", &format!("{rev}^{{tree}}")])
        .map_err(|e| {
            if crate::passes_through::passes_through(&e) {
                e
            } else {
                format!("{rev} is not a revision here ({e}).")
            }
        })?;
    let mut states = BTreeMap::new();
    for line in lines {
        let Some((meta, path)) = line.split_once('\t') else { continue };
        let fields: Vec<&str> = meta.split(' ').collect();
        let [mode, _, oid] = fields[..] else { continue };
        states.insert(path.to_string(), state_of_mode(mode, oid));
    }
    Ok(FileStates(states))
}

fn worktree(top: &Path, path: &str, mode: &str, id: &str) -> Result<String, String> {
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
        return Ok(state_of_mode(mode, id));
    }
    let bytes = std::fs::read(&full).map_err(|e| format!("{path} cannot be read: {e}"))?;
    let blob = cjin_rows::blob_id(&bytes);
    Ok(if executable(&meta, mode) { format!("{blob}+x") } else { blob })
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
