use crate::{Declaration, Passage, Reach, TestFile, TingError};

/// Queries use repository-relative paths with forward slashes.
pub trait Ting {
    /// Checks whether Ting's index has caught up with the repository's files (ruling 27). Returns Err when Ting says
    /// its index is not fresh or cannot be checked; a Ting without a freshness check returns Ok(()).
    fn check_fresh(&self) -> Result<(), TingError> {
        Ok(())
    }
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
    /// For each of `names`, every function or method of that name declared in a file under `under` (a folder; every
    /// file when empty), as `declared` says, asked in as few questions as the Ting can (ruling 70: never one per test).
    fn declared_all(&self, names: &[String], under: &str) -> Result<std::collections::BTreeMap<String, Vec<Declaration>>, TingError> {
        let mut out = std::collections::BTreeMap::new();
        for name in names {
            let found: Vec<Declaration> = self.declared(name)?.into_iter()
                .filter(|d| under.is_empty() || d.path == under || d.path.starts_with(&format!("{under}/"))).collect();
            out.insert(name.clone(), found);
        }
        Ok(out)
    }
    /// For each of `names`, every file under `under` in which it is written as a whole word: where a test a macro made
    /// from a table of names is written, when no function bears its name. By default, where it is declared.
    fn mentioned_all(&self, names: &[String], under: &str) -> Result<std::collections::BTreeMap<String, Vec<String>>, TingError> {
        Ok(self.declared_all(names, under)?.into_iter().map(|(name, found)| (name, found.into_iter().map(|d| d.path).collect())).collect())
    }
}
