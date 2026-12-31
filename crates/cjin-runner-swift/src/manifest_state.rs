pub(crate) fn manifest_state(read: std::io::Result<Vec<u8>>) -> String {
    match read {
        Ok(bytes) => cjin_rows::program_hash(&bytes),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => cjin_rows::UNREADABLE.to_string(),
        Err(_) => String::new(),
    }
}

#[cfg(test)]
#[path = "manifest_state_tests.rs"]
mod tests;
