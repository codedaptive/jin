//! `under_protected_folder`: whether macOS protects a program from the tracer library.

use std::path::Path;

use crate::protected_folders::PROTECTED_FOLDERS;

/// True when `program` is under one of `PROTECTED_FOLDERS`, compared by component, so `/binx/a` is not.
pub fn under_protected_folder(program: &Path) -> bool {
    PROTECTED_FOLDERS.iter().any(|folder| program.starts_with(folder))
}
