use crate::{Ending, RunError};

impl RunError {
    pub fn file_not_found(id: &str, file: &str) -> Self {
        Self::from(Ending::FileNotFound {
            file: file.into(),
            message: format!("{file} not found: the run of {id} could not find its own file, so nothing is stored for it"),
        })
    }
}

#[cfg(test)]
#[path = "file_not_found_tests.rs"]
mod tests;
