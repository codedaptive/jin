use std::fs::Metadata;

pub(crate) fn is_link(meta: &Metadata) -> bool {
    meta.file_type().is_symlink()
}
