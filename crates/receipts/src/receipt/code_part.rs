use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::OutsideEntry;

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
    /// Whether the folder was clean: it held no edit of its own against `commit`. A path its sparse patterns leave
    /// out is not an edit, so a sparse folder with nothing changed inside its patterns is clean (spec s7).
    pub clean: Option<bool>,
    pub sealed: bool,
    /// The state of each input the check declares in `outside`, in declared order (spec s8); empty when it declares
    /// none. Left out of the text when empty, so a receipt without outside inputs keeps its text and id; present, it
    /// is part of the text and so of the id. A receipt written before the member reads back with it empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outside: Vec<OutsideEntry>,
    /// Each variable the check names in `caller_env` and what the caller's environment held for it (spec s7): the
    /// first 16 hex digits of the SHA-256 of its value (`caller_env_hash`), `null` where it was unset, never the value.
    /// Left out of the text when the check names none, so a receipt without them keeps its text and id; present, it is
    /// part of the text and so of the id. A receipt written before the member reads back with it empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub caller_env: BTreeMap<String, Option<String>>,
}
