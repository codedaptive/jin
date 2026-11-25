//! `reader_for`: which reader a check's run gets.

use checks::{Check, Kind};

use super::program_base_name::program_base_name;
use super::reader::Reader;
use super::reader_named::reader_named;

/// The reader for `check`'s run, or the name of the runner Tensile does not have, which the `not available`
/// outcome carries as its reason: a `test` check whose runner is not registered (`Reader::RUNNERS`), or is
/// registered but not filled (no `read_run`), names that runner; one with no runner names "a test runner for" its
/// program's base name; a drive, measure or model names its runner.
pub(crate) fn reader_for(check: &Check) -> Result<Reader, String> {
    match check.kind {
        Kind::Command => Ok(Reader::Command),
        Kind::Test => match check.runner.as_deref() {
            Some(name) => reader_named(name)
                .filter(|reader| reader.runner().is_some_and(|runner| runner.read_run.is_some()))
                .ok_or_else(|| name.to_string()),
            None => Err(format!("a test runner for {}", program_name(check))),
        },
        Kind::Drive => Err("the drive runner".to_string()),
        Kind::Measure => Err("the measure runner".to_string()),
        Kind::Model => Err("the model runner".to_string()),
    }
}

/// The base name (`program_base_name`) of the check's program, `run`'s first word; empty when `run` is empty.
fn program_name(check: &Check) -> String {
    check.run.first().map(|word| program_base_name(word).to_string()).unwrap_or_default()
}
