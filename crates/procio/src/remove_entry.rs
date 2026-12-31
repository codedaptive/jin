use std::path::Path;

use crate::note_removal::note_removal;
use crate::remove_entry_result::remove_entry_result;

pub fn remove_entry(path: &Path, folder: bool) -> bool {
    note_removal(path, remove_entry_result(path, folder))
}
