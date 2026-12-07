use std::path::{Path, PathBuf};

use super::{directory_root, is_json_file, sorted_entries};

/// Every `validation/jin/<folder>/*.json` path, in path order: each real folder under the directory (a link is not
/// followed), then each plain file in it that `is_json_file` keeps. Files at the top of the directory are skipped; no
/// directory gives no paths.
pub(crate) fn receipt_file_paths(repo_root: &Path) -> Vec<PathBuf> {
    sorted_entries(&directory_root(repo_root))
        .iter()
        .filter(|path| path.symlink_metadata().is_ok_and(|meta| meta.is_dir()))
        .flat_map(|check| sorted_entries(check).into_iter().filter(|path| is_json_file(path)))
        .collect()
}
