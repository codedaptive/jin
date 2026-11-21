//! SeamError: why the lower crates, or git, could not answer a verb.
use crate::report::Problem;

/// What stopped a verb before any check had an answer.
#[derive(Debug, Clone, PartialEq)]
pub enum SeamError {
    /// This build of tn has no `lane` crate API to do `api`: the verb cannot finish.
    NotBuilt { lane: &'static str, api: &'static str },
    /// The folder is not inside a git repository.
    NotGitRepo,
    /// The named commit does not resolve.
    CommitUnresolved(String),
    /// No tensile.toml is tracked in the repository.
    NoCheckFile,
    /// The check files have problems, each at its place.
    Problems(Vec<Problem>),
    /// A program tn needs (`tool`) is not installed: the verb cannot finish.
    NotAvailable { tool: String },
    /// A program tn ran failed in a way that says nothing about the checks; the text says how.
    Broke(String),
}
