use std::path::Path;

use crate::plain::plain;

pub fn isolated(own: &Path, folder: &Path, shared: &Path) -> bool {
    plain(own)
        && plain(folder)
        && plain(shared)
        && folder != own
        && folder.starts_with(own)
        && !folder.starts_with(shared)
        && !shared.starts_with(folder)
}
