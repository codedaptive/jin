use super::Receipt;

/// A receipt with its id set and the exact text of its file, `<id>.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct SealedReceipt {
    pub receipt: Receipt,
    pub text: String,
}
