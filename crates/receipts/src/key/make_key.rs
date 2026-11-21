use crate::digest::hex_encode;

use super::{DefinitionHash, KeyError, ReceiptKey};

/// The key for a covered-code hash and a check's definition hash. Both parts must be non-empty hex; they are
/// stored lowercase.
pub fn make_key(code_hash: &str, definition: DefinitionHash<'_>) -> Result<ReceiptKey, KeyError> {
    let definition = match definition {
        DefinitionHash::Bytes(bytes) => checked_hex(&hex_encode(bytes))?,
        DefinitionHash::Hex(hex) => checked_hex(hex)?,
    };
    Ok(ReceiptKey { code: checked_hex(code_hash)?, definition })
}

fn checked_hex(value: &str) -> Result<String, KeyError> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(KeyError::NotHex(value.to_owned()));
    }
    Ok(value.to_ascii_lowercase())
}
