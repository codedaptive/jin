use serde_json::Value;

use super::{id_of_text, normalise_times, value_text_without_id, FullReceipt, NotFinite, Repeated, SealedReceipt};

/// Sets the receipt's id and writes its file text as `seal_receipt` does, over the full receipt: the id is the
/// first 16 hex of the SHA-256 of the compact text without `id` and `signature`, keys sorted, numbers, reproduces,
/// replaces, settles, the skipped names (`tests.skipped_names`) and `tests.not_counted` included. The times are
/// normalised to their words first (`normalise_times`), and a not-counted receipt's counts set to the zeros its text
/// reads back as, so the sealed receipt equals its read-back. Refuses a number, a claim's value or the tolerance that
/// is not finite, naming it (the tolerance as `tolerance`); the `Receipt`'s own floats are not checked here. The
/// caller scrubs first (`scrub_full_receipt`), then seals.
pub fn seal_full_receipt(mut full: FullReceipt) -> Result<SealedReceipt, NotFinite> {
    normalise_times(&mut full.receipt);
    if full.not_counted {
        // The text leaves the counts out (`serialize_full_receipt`) and reads them back as zeros.
        (full.receipt.tests.passed, full.receipt.tests.failed, full.receipt.tests.skipped) = (0, 0, 0);
    }
    check_finite(&full)?;
    // Turning it into a `Value` cannot fail: every map has string keys, every part's impl is derived or goes
    // through `ReceiptMirror` (`Receipt`'s own), and `FullReceipt`'s own impl only adds an array of strings and a
    // bool to that text.
    let mut value = serde_json::to_value(&full).unwrap_or(Value::Null);
    let id = id_of_text(&value_text_without_id(&value));
    value["id"] = Value::String(id.clone());
    let text = format!("{value:#}\n");
    full.receipt.id = id;
    Ok(SealedReceipt { receipt: full.receipt, text })
}

/// The first value that is not finite: each number in order, then a claim's value, then the tolerance.
fn check_finite(full: &FullReceipt) -> Result<(), NotFinite> {
    let claim = full.reproduces.iter().filter_map(|part| match &part.repeats {
        Repeated::Claim(number) => Some((number.name.as_str(), number.value)),
        Repeated::Receipt(_) => None,
    });
    let tolerance = full.reproduces.iter().map(|part| ("tolerance", part.tolerance));
    let numbers = full.numbers.iter().map(|number| (number.name.as_str(), number.value));
    match numbers.chain(claim).chain(tolerance).find(|(_, value)| !value.is_finite()) {
        Some((name, _)) => Err(NotFinite { name: name.to_owned() }),
        None => Ok(()),
    }
}
