use minisign_verify::PublicKey;

use super::SignatureError;

/// The minisign public keys a receipt's signature is checked against, as `validation/tensile.pub` holds them at the
/// trusted ref.
#[derive(Clone, Debug)]
pub struct TrustedKeys {
    pub(super) keys: Vec<PublicKey>,
}

impl TrustedKeys {
    /// The keys of a key file's text, one base64 public key per line. Blank lines, `#` comments and minisign's
    /// `untrusted comment:` lines are skipped, so a whole minisign `.pub` file can be pasted in. Empty text is no keys.
    pub fn from_key_file(text: &str) -> Result<TrustedKeys, SignatureError> {
        let keys = text
            .lines()
            .enumerate()
            .map(|(index, line)| (index + 1, line.trim()))
            .filter(|(_, line)| !(line.is_empty() || line.starts_with('#') || line.starts_with("untrusted comment:")))
            .map(|(line, key)| {
                PublicKey::from_base64(key).map_err(|error| SignatureError::KeyFile { line, why: error.to_string() })
            })
            .collect::<Result<_, _>>()?;
        Ok(TrustedKeys { keys })
    }
}
