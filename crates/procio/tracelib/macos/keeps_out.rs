use crate::under_protected_folder::under_protected_folder;
use std::fs::File;
use std::path::Path;

#[path = "code_directory.rs"]
mod code_directory;

pub(crate) fn keeps_out(path: &Path, file: &File) -> bool {
    under_protected_folder(path)
        || code_directory::code_directory(file)
            .and_then(|(_, _, signed)| signed)
            .is_some_and(|(runtime, _, platform, library_validation)| runtime || platform || library_validation)
}
