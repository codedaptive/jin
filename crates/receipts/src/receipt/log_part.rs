use serde::{Deserialize, Serialize};

/// The log's length and hash; the log itself stays in the store of the machine that ran it. Made from the log's bytes,
/// `chars` is the character count of `String::from_utf8_lossy` over them and `hash` is their `sha256_hex`;
/// `log_part_from_path` streams a file to the same values.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LogPart {
    /// Length in characters.
    pub chars: u64,
    pub hash: String,
}
