use crate::under_protected_folder::under_protected_folder;
use std::fs::File;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

#[path = "../../../tracelib/macos/code_directory.rs"]
mod code_directory;
#[path = "../../../tracelib/macos/entitlements.rs"]
mod entitlements;

pub(crate) fn system_protects(path: &Path) -> bool {
    if under_protected_folder(path) { return true; }
    let Ok(file) = File::open(path) else { return false };
    if file.metadata().is_ok_and(|m| m.permissions().mode() & 0o6000 != 0) { return true; }
    let Some((_, _, signed, restricted)) = code_directory::code_directory(&file) else { return false };
    restricted || signed.is_some_and(|(runtime, _, _, validation, (allow_dyld, disable_validation))| {
        (runtime && !allow_dyld) || ((runtime || validation) && !disable_validation)
    })
}
