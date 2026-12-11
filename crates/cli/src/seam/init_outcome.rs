//! InitOutcome: what `ccjin init` did in a repository.
use super::{CheckFileOutcome, GitattributesLine};

/// What `ccjin init` did in the repository holding the folder it was given.
#[derive(Debug, Clone, PartialEq)]
pub struct InitOutcome {
    /// What it did about the jin.toml at the repository's top.
    pub check_file: CheckFileOutcome,
    /// Whether it made validation/jin/ (with an empty .gitkeep), which was missing or held no entry.
    pub made_folder: bool,
    /// What it did about the line `validation/jin/** -diff merge=binary` in the .gitattributes at the top.
    pub gitattributes: GitattributesLine,
    /// The folder ccjin ran in, from the repository's top and '/'-separated ("" at the top).
    pub ran_in: String,
}
