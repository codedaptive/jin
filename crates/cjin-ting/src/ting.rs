use crate::{Declaration, Passage, Reach, TestFile, TingError};

/// Queries use repository-relative paths with forward slashes.
pub trait Ting {
    /// Lists indexed tests and their declared levels.
    fn test_files(&self) -> Result<Vec<TestFile>, TingError>;
    /// Finds tests downstream of any changed file.
    fn reach(&self, changed: &[String]) -> Result<Reach, TingError>;
    /// Describes the route from a test to a zone.
    fn passage(&self, test: &str, zone_paths: &[String]) -> Result<Passage, TingError>;
    /// The files under `among` (each a file or a folder) that use a file of `files` directly, through one edge of the
    /// index's dependency graph, as the answer's `tests`, with Ting's completeness notes. A Ting that cannot answer
    /// says so.
    fn dependents(&self, _files: &[String], _among: &[String]) -> Result<Reach, TingError> {
        Err(TingError::Other("this Ting cannot list the files that use a file".into()))
    }
    /// Every function or method named exactly `name` the index holds, each with its file and qualified name, so a
    /// runner whose test tool names a test but not its file finds where it is declared (ruling 58). A Ting that
    /// cannot answer says so.
    fn declared(&self, _name: &str) -> Result<Vec<Declaration>, TingError> {
        Err(TingError::Other("this Ting cannot say where a function is declared".into()))
    }
}
