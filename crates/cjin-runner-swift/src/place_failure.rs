use std::{io, path::PathBuf};

pub(crate) fn place_failure(
    failed: Option<(PathBuf, io::Error)>,
    walked: Result<(), (PathBuf, io::Error)>,
) -> Option<(PathBuf, io::Error)> {
    failed.or(walked.err())
}

#[cfg(test)]
#[path = "place_failure_tests.rs"]
mod tests;
