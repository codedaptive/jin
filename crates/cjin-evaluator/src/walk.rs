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
            Err(_) => {
                leaves.push(folder);
                continue;
            }
        };
        for entry in entries {
            match entry.and_then(|entry| Ok((entry.file_type()?, entry.path()))) {
                Ok((kind, path)) if kind.is_dir() => pending.push(path),
                Ok((_, path)) => leaves.push(path),
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                Err(_) => {
                    leaves.push(folder);
                    break;
                }
            }
        }
    }
    Ok(leaves)
}
