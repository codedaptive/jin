use crate::unique_id::unique_id;
use std::{fs, path::Path};

pub(crate) fn discard(path: &Path) {
    let old = path.with_file_name(format!(".old-{}", unique_id()));
    if fs::rename(path, &old).is_ok() {
        let _ = fs::remove_dir_all(old);
    }
}
