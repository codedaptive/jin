use crate::key::ReceiptKey;

use super::CommitReceipt;

/// One sound check at a commit: its key over the commit's code and the commit's own receipts of that check, each with
/// its bytes and its signature's bytes.
#[derive(Clone, Debug)]
pub(crate) struct CheckRead {
    pub(crate) check: checks::Check,
    pub(crate) key: ReceiptKey,
    /// The receipts under the commit's `validation/tensile/` whose check id is this check's, any key.
    pub(crate) receipts: Vec<CommitReceipt>,
}
