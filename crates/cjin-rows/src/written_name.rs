pub fn written_name(path: &str) -> &str {
    if path.is_empty() { "." } else { path }
}

#[cfg(test)]
#[path = "written_name_tests.rs"]
mod written_name_tests;
