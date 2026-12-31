//! `under_protected_folder`: whether macOS protects a program from the tracer library.

use std::path::Path;

use crate::protected_folders::PROTECTED_FOLDERS;

pub fn under_protected_folder(program: &Path) -> bool {
    !program.starts_with("/usr/local") && PROTECTED_FOLDERS.iter().any(|folder| program.starts_with(folder))
}
