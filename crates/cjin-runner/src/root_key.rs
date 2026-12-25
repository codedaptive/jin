pub fn root_key(root: &str) -> String {
    match cjin_cases::normal_path(root) {
        top if top.is_empty() => ".".to_string(),
        path => path,
    }
}

#[cfg(test)]
#[path = "root_key_tests.rs"]
mod tests;
