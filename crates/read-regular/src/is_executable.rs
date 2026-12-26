use std::fs::Metadata;

#[cfg(unix)]
pub fn is_executable(meta: &Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
pub fn is_executable(_meta: &Metadata) -> bool {
    false
}

#[cfg(all(test, unix))]
#[path = "is_executable_tests.rs"]
mod is_executable_tests;
