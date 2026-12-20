use std::fs::File;
use std::path::Path;

#[path = "../../../tracelib/macos/code_directory.rs"]
mod code_directory;

pub(crate) fn system_protects(path: &Path) -> bool {
    File::open(path)
        .ok()
        .and_then(|file| code_directory::code_directory(&file))
        .and_then(|(_, _, signed)| signed)
        .is_some_and(|(runtime, entitled, _, library_validation)| runtime || entitled || library_validation)
}
