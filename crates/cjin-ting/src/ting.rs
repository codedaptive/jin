use crate::{Passage, Reach, TestFile, TingError};

/// Queries use repository-relative paths with forward slashes.
pub trait Ting {
    /// Lists indexed tests and their declared levels.
    fn test_files(&self) -> Result<Vec<TestFile>, TingError>;
    /// Finds tests downstream of any changed file.
    fn reach(&self, changed: &[String]) -> Result<Reach, TingError>;
    /// Describes the route from a test to a zone.
    fn passage(&self, test: &str, zone_paths: &[String]) -> Result<Passage, TingError>;
}
