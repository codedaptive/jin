use crate::receipt::Receipt;

/// One receipt a commit holds, with the bytes it was read from and the bytes of the `<id>.json.minisig` beside it,
/// `None` when the commit holds none; the signature is verified over exactly those bytes.
#[derive(Clone, Debug)]
pub(crate) struct CommitReceipt {
    pub(crate) receipt: Receipt,
    pub(crate) bytes: Vec<u8>,
    pub(crate) signature: Option<Vec<u8>>,
}
