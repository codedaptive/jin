use crate::receipt::Receipt;

use super::Narrowing;

/// Whether `receipt` was made under the outside state `narrowing` asks for: true when the narrowing does not ask
/// (`outside` is `None`), else only when the receipt's `code.outside` equals the asked list whole, order included
/// (spec s8). The outside state is not part of the key, so a receipt under another state is still the same key's
/// receipt: `narrowing_admits` refuses it, so as the newest attempt it hides the older receipts it competes with, and
/// the newest governs, answering only where its outside state matches.
pub(crate) fn outside_matches(receipt: &Receipt, narrowing: &Narrowing) -> bool {
    narrowing.outside.as_ref().is_none_or(|asked| receipt.code.outside == *asked)
}
