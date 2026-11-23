use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::directory::write_atomic;
use crate::store::Store;

use super::SigningKey;

/// Signs the receipt `file` with `key` into `<file>.minisig`, with the trusted comment `tensile <check> <id>`. The
/// `.minisig` is written whole or not at all; its scratch file goes in the store's `.tensile/tmp`, on the same
/// filesystem as a receipt under the store's root, and `open_store` empties a dead writer's leftovers from it.
pub fn sign_receipt(store: &Store, file: &Path, key: &SigningKey, check: &str, id: &str) -> io::Result<()> {
    let bytes = fs::read(file)?;
    let signature = minisign::sign(None, &key.secret, bytes.as_slice(), Some(&format!("tensile {check} {id}")), None)
        .map_err(io::Error::other)?;
    let mut target = PathBuf::from(file);
    target.as_mut_os_string().push(".minisig");
    write_atomic(&target, signature.into_string().as_bytes(), &store.tmp_dir())
}
