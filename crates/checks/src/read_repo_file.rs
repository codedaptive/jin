//! `read_repo_file`: one file's bytes, read through the caller's reader.

use crate::{CoverError, RepoReader};

/// The bytes of the file at the repository-relative `path`. The reader failing to read it is a read failure naming
/// the file and the reader's text: "{path} could not be read ({why}): check that git can read the repository, then
/// run again".
pub(crate) fn read_repo_file(reader: &dyn RepoReader, path: &str) -> Result<Vec<u8>, CoverError> {
    reader.read_file(path).map_err(|why| {
        CoverError::read_failure(format!(
            "{path} could not be read ({why}): check that git can read the repository, then run again"
        ))
    })
}

#[cfg(test)]
#[path = "read_repo_file_tests.rs"]
mod read_repo_file_tests;
