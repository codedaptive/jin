pub fn root_key(root: &str) -> String {
    cjin_rows::written_name(&cjin_cases::normal_path(root)).to_string()
}

#[cfg(test)]
#[path = "root_key_tests.rs"]
mod tests;
