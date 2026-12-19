use super::{path_state::path_state, unreadable::unreadable, walk::walk};
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn out_state(path: &Path) -> String {
    if std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir()) {
        names_state(path)
    } else {
        path_state(path)
    }
}

fn names_state(dir: &Path) -> String {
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
