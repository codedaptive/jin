use read_regular::PathKind;
use std::path::{Path, PathBuf};

pub(crate) fn resolve_read(base: &Path, path: &Path) -> Result<(PathBuf, bool), crate::UnseenWhy> {
    if path.is_relative() && base.is_relative() {
        return Err(crate::UnseenWhy::UnknownBase);
    }
    Ok(plain_path::key_or_named(&base.join(path), |e| PathKind::from(e) == PathKind::Absent))
}
