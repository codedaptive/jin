use crate::key::ReceiptKey;

use super::CommitReceipt;

/// One sound check at a commit: its key over the commit's code and the commit's own receipts of that check, each kept
/// with its blob id.
#[derive(Clone, Debug)]
pub(crate) struct CheckRead {
    pub(crate) check: checks::Check,
    pub(crate) key: ReceiptKey,
    /// The receipts under the commit's `validation/jin/` whose check id is this check's, any key, less those a newer
    /// one of the same key and platform names in its `replaces` (`read_commit`).
    pub(crate) receipts: Vec<CommitReceipt>,
}
