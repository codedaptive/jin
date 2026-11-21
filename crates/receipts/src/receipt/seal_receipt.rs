use super::{receipt_id, receipt_value, Receipt, SealedReceipt};

/// Sets the receipt's id and writes its file text: pretty JSON, keys sorted, with a trailing newline. The file
/// is named `<id>.json`. The caller scrubs first, then seals.
pub fn seal_receipt(mut receipt: Receipt) -> SealedReceipt {
    receipt.id = receipt_id(&receipt);
    let text = format!("{:#}\n", receipt_value(&receipt));
    SealedReceipt { receipt, text }
}
