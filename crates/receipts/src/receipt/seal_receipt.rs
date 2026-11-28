use super::{normalise_times, receipt_id, receipt_value, Receipt, SealedReceipt};

/// Sets the receipt's id and writes its file text: pretty JSON, keys sorted, with a trailing newline. The file
/// is named `<id>.json`. The times are normalised to their words first (`normalise_times`), so the sealed receipt
/// equals its read-back. The caller scrubs first, then seals.
pub fn seal_receipt(mut receipt: Receipt) -> SealedReceipt {
    normalise_times(&mut receipt);
    receipt.id = receipt_id(&receipt);
    let text = format!("{:#}\n", receipt_value(&receipt));
    SealedReceipt { receipt, text }
}
