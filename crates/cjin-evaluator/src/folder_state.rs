use super::{unreadable::unreadable, walk::walk};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(super) fn folder_state(dir: &Path) -> (String, Vec<PathBuf>) {
    let leaves = match walk(dir, |folder| {
        Ok(std::fs::read_dir(folder)?.map(|entry| {
            let entry = entry?;
            Ok((entry.path(), entry.file_type()?.is_dir()))
        }))
    }) {
        Ok(leaves) => leaves,
        Err(e) if e.kind() == ErrorKind::PermissionDenied => return (unreadable(), Vec::new()),
        Err(_) => return (cjin_rows::ABSENT.into(), Vec::new()),
    };
    let mut names: Vec<_> = leaves.iter()
        .filter_map(|leaf| leaf.strip_prefix(dir).ok())
        .map(|path| path.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"))
        .collect();
    names.sort();
    (cjin_tree::listing_hash(names.iter()), leaves)
}
