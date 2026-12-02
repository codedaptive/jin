use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The code the run was about.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CodePart {
    /// The covered-code hash before the run; the key's code part.
    pub before: String,
    /// The covered-code hash after the run; differing from `before` means the code moved under the run.
    pub after: String,
    /// How the cover was decided: `whole`, `declared` or `package`.
    pub cover: String,
    pub paths: Vec<String>,
    /// Each covered path and its entry digest, so a later call can say which files changed.
    pub files: BTreeMap<String, String>,
    /// The commit the folder stood on.
    pub commit: Option<String>,
    /// Whether the folder was clean.
    pub clean: Option<bool>,
    pub sealed: bool,
}
