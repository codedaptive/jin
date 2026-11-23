use std::fmt;

/// A minisign public key in base64: the one line `validation/tensile.pub` takes for it, as
/// `TrustedKeys::from_key_file` reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicLine(pub String);

impl fmt::Display for PublicLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
