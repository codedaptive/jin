use crate::{unreadable_kind::unreadable_kind, Uncollected};
use std::path::Path;

pub fn mark_unreadable(top: &Path, files: &mut [Uncollected]) {
    for file in files {
        file.unreadable = unreadable_kind(read_regular::look(&top.join(&file.path)));
    }
}
