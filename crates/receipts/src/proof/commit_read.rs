use crate::receipt::ReceiptFileError;

use super::CheckRead;

/// What a commit holds for its proof, read from the commit alone: its check files' sound checks with their keys and
/// receipts, and the problems found on the way.
#[derive(Clone, Debug)]
pub(crate) struct CommitRead {
    /// The commit's id, lowercase hex.
    pub(crate) commit: String,
    /// Whether the commit holds at least one `jin.toml`.
    pub(crate) has_check_file: bool,
    /// The sound checks, in the order `checks::read_checks` gives them (check files sorted by path).
    pub(crate) checks: Vec<CheckRead>,
    /// The problems in the commit's check files.
    pub(crate) problems: Vec<checks::Problem>,
    /// The commit's files under `validation/jin/` that look like receipts and are not, or whose
    /// blob cannot be read.
    pub(crate) refused: Vec<ReceiptFileError>,
}
