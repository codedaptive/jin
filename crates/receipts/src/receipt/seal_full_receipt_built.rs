use serde_json::Value;

use crate::build::sign;

use super::{seal_full_receipt, FullReceipt, NotFinite, SealedReceipt};

/// Seals the full receipt as `seal_full_receipt` does, made by `build` and signed by it, in the order
/// `seal_receipt_built` sets: the build, then the receipt as `seal_full_receipt` seals it (the times normalised to
/// their words, a not-counted receipt's counts zeroed, so the sealed receipt equals its read-back) with the id over
/// the full text without `id` and `signature` (numbers, reproduces, replaces, settles, skipped names and
/// `not_counted` included), then the signature, the HMAC under `build_key(build)` over the bytes of the id (`sign`),
/// so it covers every value of the full receipt through the id; the id hashes its compact JSON with keys sorted, so
/// the file's layout is not covered. The text carries `build` and `signature` at the top level. Refuses a value that
/// is not finite as `seal_full_receipt` does.
pub fn seal_full_receipt_built(mut full: FullReceipt, build: &str) -> Result<SealedReceipt, NotFinite> {
    full.receipt.build = Some(build.to_owned());
    full.receipt = seal_full_receipt(full.clone())?.receipt;
    full.receipt.signature = Some(sign(&full.receipt.id, build));
    // Turning it into a `Value` cannot fail, as in `seal_full_receipt`.
    let value = serde_json::to_value(&full).unwrap_or(Value::Null);
    Ok(SealedReceipt { text: format!("{value:#}\n"), receipt: full.receipt })
}
