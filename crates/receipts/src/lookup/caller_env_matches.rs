use crate::receipt::Receipt;

use super::Narrowing;

/// Whether `receipt` was made under the caller's values `narrowing` asks for: true when the narrowing does not ask
/// (`caller_env` is `None`), else only when the receipt's `code.caller_env` equals the asked map whole, names and
/// values (spec s8). The values are matched beside the key, not in it, so a receipt under other values is still the
/// same key's receipt: `narrowing_admits` refuses it, so as the newest attempt it hides the older receipts it competes
/// with, and the newest governs, answering only where the caller's values match.
pub(crate) fn caller_env_matches(receipt: &Receipt, narrowing: &Narrowing) -> bool {
    narrowing.caller_env.as_ref().is_none_or(|asked| receipt.code.caller_env == *asked)
}
