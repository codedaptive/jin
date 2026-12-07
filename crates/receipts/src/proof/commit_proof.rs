use crate::receipt::ReceiptFileError;

use super::CheckProof;

/// What a commit proves (spec s12), read from the commit alone: its check files, its checks with their receipts,
/// and the problems found on the way.
#[derive(Clone, Debug)]
pub struct CommitProof {
    /// The commit's id, lowercase hex.
    pub commit: String,
    /// Whether the commit holds at least one `jin.toml`.
    pub has_check_file: bool,
    /// The sound checks, in the order `checks::read_checks` gives them (check files sorted by path).
    pub checks: Vec<CheckProof>,
    /// The problems in the commit's check files.
    pub problems: Vec<checks::Problem>,
    /// The commit's files under `validation/jin/` that look like receipts and are not, or whose
    /// blob cannot be read; none of them answers.
    pub refused: Vec<ReceiptFileError>,
}
