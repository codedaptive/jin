//! InitOutcome: what `tn init` did in a repository.
use super::CheckFileOutcome;

/// What `tn init` did in the repository holding the folder it was given.
#[derive(Debug, Clone, PartialEq)]
pub struct InitOutcome {
    /// What it did about the tensile.toml at the repository's top.
    pub check_file: CheckFileOutcome,
    /// Whether it made validation/tensile/ (with an empty .gitkeep), which was missing or held no entry.
    pub made_folder: bool,
    /// Whether it added the line `validation/tensile/** -diff` to the .gitattributes at the top.
    pub added_line: bool,
}
