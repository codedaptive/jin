//! `reader_for`: which reader a check's run gets.

use std::path::Path;

use checks::{Check, Kind};

use super::reader::Reader;

/// The reader for `check`'s run, or the name of the runner Tensile does not have, which the `not available`
/// outcome carries as its reason: a `test` check whose runner is neither `cargo` nor `junit` names that runner; one
/// with no runner names "a test runner for" its program's base name; a drive, measure or model names its runner.
pub(crate) fn reader_for(check: &Check) -> Result<Reader, String> {
    match check.kind {
        Kind::Command => Ok(Reader::Command),
        Kind::Test => match check.runner.as_deref() {
            Some("cargo") => Ok(Reader::Cargo),
            Some("junit") => Ok(Reader::Junit),
            Some(other) => Err(other.to_string()),
            None => Err(format!("a test runner for {}", program_name(check))),
        },
        Kind::Drive => Err("the drive runner".to_string()),
        Kind::Measure => Err("the measure runner".to_string()),
        Kind::Model => Err("the model runner".to_string()),
    }
}

/// The base name of the check's program, `run`'s first word; empty when `run` is empty.
fn program_name(check: &Check) -> String {
    check
        .run
        .first()
        .and_then(|word| Path::new(word).file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}
