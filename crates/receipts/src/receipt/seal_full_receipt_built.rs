use serde_json::Value;

use crate::build::sign;

use super::{normalise_times, seal_full_receipt, FullReceipt, NotFinite, SealedReceipt};

/// Seals the full receipt as `seal_full_receipt` does, made by `build` and signed by it, in the order
/// `seal_receipt_built` sets: the times normalised to their words (`normalise_times`), so the sealed receipt equals
/// its read-back; the build, then the id over the full text without `id` and `signature` (numbers,
/// reproduces, replaces and skipped names included), then the signature, the HMAC under `build_key(build)` over the
/// bytes of the id (`sign`), so it covers every value of the full receipt through the id; the id hashes its compact
/// JSON with keys sorted, so the file's layout is not covered. The text carries `build` and
/// `signature` at the top level. Refuses a value that is not finite as `seal_full_receipt` does.
pub fn seal_full_receipt_built(mut full: FullReceipt, build: &str) -> Result<SealedReceipt, NotFinite> {
    normalise_times(&mut full.receipt);
    full.receipt.build = Some(build.to_owned());
    full.receipt.id = seal_full_receipt(full.clone())?.receipt.id;
    full.receipt.signature = Some(sign(&full.receipt.id, build));
    // Turning it into a `Value` cannot fail, as in `seal_full_receipt`.
    let value = serde_json::to_value(&full).unwrap_or(Value::Null);
    Ok(SealedReceipt { text: format!("{value:#}\n"), receipt: full.receipt })
}
