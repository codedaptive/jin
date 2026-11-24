use crate::build::sign;

use super::{receipt_id, receipt_value, Receipt, SealedReceipt};

/// Seals the receipt as `seal_receipt` does, made by `build` and signed by it. The build is set first, so the id
/// covers it; then the id, over the text without `id` and `signature`; then the signature, the HMAC under
/// `build_key(build)` over the bytes of the id (`sign`), so it covers every value of the receipt through the id; the id
/// hashes its compact JSON with keys sorted, so the file's layout is not covered.
pub fn seal_receipt_built(mut receipt: Receipt, build: &str) -> SealedReceipt {
    receipt.build = Some(build.to_owned());
    receipt.id = receipt_id(&receipt);
    receipt.signature = Some(sign(&receipt.id, build));
    let text = format!("{:#}\n", receipt_value(&receipt));
    SealedReceipt { receipt, text }
}
