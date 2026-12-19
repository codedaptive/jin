pub(super) fn workspace_key(text: &str) -> String {
    cjin_rows::blob_id(text.as_bytes())[..16].to_owned()
}

#[cfg(test)]
#[path = "workspace_key_tests.rs"]
mod tests;
