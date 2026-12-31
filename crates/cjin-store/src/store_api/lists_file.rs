pub fn lists_file(tests: &[String], test_files: &[(String, String)], file: &str) -> bool {
    test_files.iter().any(|(id, path)| {
        tests.contains(id) && (path == file || (path.ends_with('/') && file.starts_with(path.as_str())))
    })
}

#[cfg(test)]
#[path = "lists_file_tests.rs"]
mod tests;
