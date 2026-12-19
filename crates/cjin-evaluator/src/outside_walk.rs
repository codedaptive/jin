use super::{path_state::path_state, unreadable::unreadable};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub(super) fn walk(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut leaves = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(e) if folder == dir => return Err(e),
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) if e.kind() == ErrorKind::PermissionDenied => {
                leaves.push(folder);
                continue;
            }
            Err(e) => return Err(e),
        };
        for entry in entries {
            let entry = entry?;
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => pending.push(entry.path()),
                Ok(_) => leaves.push(entry.path()),
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            }
        }
    }
    Ok(leaves)
}

pub(super) fn names_state(dir: &Path) -> String {
    let leaves = match walk(dir) {
        Ok(leaves) => leaves,
        Err(e) if e.kind() == ErrorKind::PermissionDenied => return unreadable(),
        Err(_) => return cjin_rows::ABSENT.into(),
    };
    let mut names: Vec<_> = leaves.iter()
        .filter_map(|leaf| leaf.strip_prefix(dir).ok())
        .map(|path| path.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"))
        .collect();
    names.sort();
    cjin_tree::listing_hash(names.iter())
}

pub(super) fn out_state(path: &Path) -> String {
    if path.is_dir() {
        names_state(path)
    } else {
        path_state(path)
    }
}
