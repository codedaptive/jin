use std::path::{Component, Path};

pub(crate) fn plain(path: &Path) -> bool {
    path.is_absolute() && !path.components().any(|c| matches!(c, Component::CurDir | Component::ParentDir))
}
