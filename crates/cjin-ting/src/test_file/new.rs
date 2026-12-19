use super::TestFile;

impl TestFile {
    pub fn new(path: impl Into<String>) -> Self {
        Self { path: path.into(), level: None }
    }
}

#[cfg(test)]
#[path = "new_tests.rs"]
mod tests;
