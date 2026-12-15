use crate::CliTing;
use std::path::PathBuf;

impl CliTing {
    /// Uses this program and repository top for every query.
    pub fn new(program: impl Into<PathBuf>, top: impl Into<PathBuf>) -> Self {
        Self { program: program.into(), top: top.into() }
    }
}
