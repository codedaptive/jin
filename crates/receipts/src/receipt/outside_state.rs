use serde::{Deserialize, Serialize};

/// The state of one input a check declares in `outside` when the run started (spec s8): a file's or a folder's
/// content digest; for a checkout, its commit (empty when the checkout has no commit) and the digest of its
/// uncommitted changes, untracked files included; or `Absent` for an input that is missing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OutsideState {
    File { digest: String },
    Folder { digest: String },
    Checkout { commit: String, changes_digest: String },
    Absent,
}
