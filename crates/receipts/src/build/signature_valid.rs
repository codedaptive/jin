use crate::receipt::Receipt;

use super::sign;

/// Whether the receipt carries a build and a signature, and the signature is the one that build makes over the
/// receipt's id (`sign`). It trusts `receipt.id`: a receipt read from a file or a commit had its id checked against
/// its text (`checked_receipt_value`), so there a valid signature covers every value of the receipt (the id hashes
/// its compact JSON with keys sorted, so the file's layout is not covered); a receipt taken from the store's index
/// (`.tensile/index.json`) is trusted as that local cache holds it, without that check. A plain
/// comparison is enough: the key is public by design, so there is no secret to leak by timing.
pub fn signature_valid(receipt: &Receipt) -> bool {
    match (&receipt.build, &receipt.signature) {
        (Some(build), Some(signature)) => *signature == sign(&receipt.id, build),
        _ => false,
    }
}
