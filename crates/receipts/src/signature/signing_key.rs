use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use minisign::{SecretKey, SecretKeyBox};

use super::SigningKeyError;

/// A decrypted minisign secret key, ready to sign receipts.
pub struct SigningKey {
    pub(super) secret: SecretKey,
}

impl SigningKey {
    /// The key in minisign's password-encrypted secret-key file at `path`, decrypted with `password`. A missing file
    /// is `Missing`, a password that does not decrypt it is `WrongPassword`, anything else is `Unreadable`. The `.pub`
    /// beside it is not read: signing needs the secret key alone.
    pub fn load(path: &Path, password: &str) -> Result<SigningKey, SigningKeyError> {
        let text = fs::read_to_string(path).map_err(|error| match error.kind() {
            ErrorKind::NotFound => SigningKeyError::Missing { path: path.to_path_buf() },
            _ => SigningKeyError::Unreadable { path: path.to_path_buf(), why: error.to_string() },
        })?;
        // The password is always passed: with None, minisign prompts for one on the terminal.
        SecretKeyBox::from_string(&text)
            .and_then(|key_box| SecretKey::from_box(key_box, Some(password.to_string())))
            .map(|secret| SigningKey { secret })
            .map_err(|error| {
                // minisign's error has no public kind accessor; its checksum failure after decryption reads
                // "Wrong password for that key", so the text is the one way to tell a wrong password apart.
                let why = error.to_string();
                if why.contains("Wrong password") {
                    SigningKeyError::WrongPassword { path: path.to_path_buf() }
                } else {
                    SigningKeyError::Unreadable { path: path.to_path_buf(), why }
                }
            })
    }
}

/// Shows the key id only: minisign's own `Debug` prints the secret key's bytes.
impl fmt::Debug for SigningKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key_id: String = self.secret.keynum().iter().map(|byte| format!("{byte:02x}")).collect();
        f.debug_struct("SigningKey").field("key_id", &key_id).finish()
    }
}
