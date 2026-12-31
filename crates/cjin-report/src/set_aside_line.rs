use std::path::Path;

pub fn set_aside_line(old: &Path, new: &Path) -> String {
    format!("store set aside: {} is no longer read; results are kept in {}", old.display(), new.display())
}
