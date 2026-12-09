//! `under_protected_folder`: whether macOS protects a program from the tracer library.

use std::path::Path;

/// The folders spec s8 names whose programs the system protects (SIP): they drop `DYLD_INSERT_LIBRARIES`.
const PROTECTED: [&str; 4] = ["/usr/bin", "/bin", "/sbin", "/System"];

/// True when `program` is under one of the protected folders, compared by component, so `/binx/a` is not.
pub fn under_protected_folder(program: &Path) -> bool {
    PROTECTED.iter().any(|folder| program.starts_with(folder))
}
