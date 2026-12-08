use std::fs;
use std::io;
use std::path::Path;

use crate::directory::sorted_entries;

use super::layout::SCOPE_EXTENSION;

/// Removes each `<id>.scope` file in `folder` with no `<id>.json` file beside it: what a run killed inside the store's
/// copy leaves, since the scope is written before the receipt. It stops at the first removal that fails. A missing
/// folder has nothing to remove.
pub(super) fn remove_orphan_scopes(folder: &Path) -> io::Result<()> {
    for path in sorted_entries(folder) {
        if path.extension().is_some_and(|extension| extension == SCOPE_EXTENSION)
            && path.is_file()
            && !path.with_extension("json").is_file()
        {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}
