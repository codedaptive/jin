use std::fmt;

/// What one receipt's signature shows, against the trusted keys (spec s7 guard 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignatureStatus {
    /// Signed by a trusted key, and the signature verifies over the receipt's bytes.
    Valid,
    /// The receipt has no `.minisig`.
    Unsigned,
    /// A `.minisig` that cannot be read, or whose signature does not verify under the trusted key whose id it names:
    /// why.
    Bad(String),
    /// A readable `.minisig` whose key id is none of the trusted keys.
    UntrustedKey,
}

impl fmt::Display for SignatureStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignatureStatus::Valid => write!(f, "signed"),
            SignatureStatus::Unsigned => write!(f, "unsigned"),
            SignatureStatus::Bad(why) => write!(f, "bad signature: {why}"),
            SignatureStatus::UntrustedKey => write!(f, "untrusted key"),
        }
    }
}
