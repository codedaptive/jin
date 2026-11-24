//! `Changes`: the answer of `Vcs::changes`.

use super::ChangedPath;

/// The changed paths and, separately, the zero-context unified patch of the same changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes {
    /// Each changed path, relative to the folder asked about, in the system's order.
    pub paths: Vec<ChangedPath>,
    /// The patch text (`+++ b/<path>` headers, `@@` hunks with no context lines); None when the patch alone could not
    /// be read, so a caller can tell unknown line ranges from unchanged ones.
    pub patch: Option<String>,
}
