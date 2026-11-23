use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use minisign::{KeyPair, PublicKey};

use super::{key_path_allowed, PublicLine, SigningKeyError};

/// Makes a minisign key pair in `dir`: `signing.key`, encrypted with `password` and readable by its owner alone where
/// the platform has file modes, and `signing.pub` beside it. Returns the public key's line for
/// `validation/tensile.pub`. A key path inside a working copy, an empty password or an existing `signing.key` is
/// refused before any key is made, so a refusal writes nothing. An existing `signing.pub` with no `signing.key` is
/// replaced: a public half without its secret is stale, and the new one must match the new key.
pub fn new_key_pair(dir: &Path, password: &str) -> Result<PublicLine, SigningKeyError> {
    let secret_path = dir.join("signing.key");
    key_path_allowed(&secret_path)?;
    if password.is_empty() {
        return Err(SigningKeyError::EmptyPassword);
    }
    if secret_path.exists() {
        return Err(SigningKeyError::AlreadyExists { path: secret_path });
    }
    fs::create_dir_all(dir).map_err(|error| write_error(dir, error.to_string()))?;
    let (secret_text, public) = KeyPair::generate_encrypted_keypair(Some(password.to_string()))
        .and_then(|pair| pair.sk.to_box(None).map(|key_box| (key_box.into_string(), pair.pk)))
        .map_err(|error| write_error(&secret_path, error.to_string()))?;
    write_secret(&secret_path, &secret_text)?;
    let public_path = dir.join("signing.pub");
    if let Err(why) = write_public(&public_path, &public) {
        // A key with no public half would refuse every retry as AlreadyExists, so the key this call made goes too.
        let _ = fs::remove_file(&secret_path);
        return Err(write_error(&public_path, why));
    }
    Ok(PublicLine(public.to_base64()))
}

/// Writes the secret key's text to a new file. `create_new` refuses a file that appeared since the existence check,
/// so two runs at once cannot replace each other's key. Mode 0600, less any bits the umask clears, where the platform
/// has modes; elsewhere the file takes the default access of its folder. A file left part-written is removed, for the
/// same reason as a missing public half.
fn write_secret(path: &Path, text: &str) -> Result<(), SigningKeyError> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(path).map_err(|error| match error.kind() {
        ErrorKind::AlreadyExists => SigningKeyError::AlreadyExists { path: path.to_path_buf() },
        _ => write_error(path, error.to_string()),
    })?;
    file.write_all(text.as_bytes()).map_err(|error| {
        let _ = fs::remove_file(path);
        write_error(path, error.to_string())
    })
}

/// Writes the public key in minisign's `.pub` format.
fn write_public(path: &Path, key: &PublicKey) -> Result<(), String> {
    let text = key.to_box().map_err(|error| error.to_string())?.into_string();
    fs::write(path, text).map_err(|error| error.to_string())
}

fn write_error(path: &Path, why: String) -> SigningKeyError {
    SigningKeyError::Write { path: path.to_path_buf(), why }
}
