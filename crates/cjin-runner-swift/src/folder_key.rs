use std::path::Path;

pub(crate) fn folder_key(top: &Path) -> String {
    let canonical = top.canonicalize();
    cjin_rows::program_hash(canonical.as_deref().unwrap_or(top).as_os_str().as_encoded_bytes())[..16].to_string()
}

#[cfg(test)]
#[path = "folder_key_tests.rs"]
mod tests;
