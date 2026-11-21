use std::path::Path;

use super::{SignatureError, TrustedKeys};
use crate::git::{list_tree, read_blobs};

/// The ref whose key file is trusted when the caller names none. A key file is read from a branch the caller trusts,
/// never from the commit being judged, so a key added in that commit does not vouch for it (spec s7 guard 4).
const DEFAULT_TRUST_REF: &str = "main";

/// The key file's path in a commit's tree.
const KEY_FILE: &str = "validation/tensile.pub";

/// The trusted keys: `validation/tensile.pub` as it stands at `trust_ref`, or at `main` when that is `None`. Read from
/// git, never from the working folder. A tree without the file trusts no key. The file's bytes are read as UTF-8
/// lossily: a line spoiled by bytes that are not UTF-8 is then not a key, and says so with its line number.
pub fn read_trusted_keys(repo: &Path, trust_ref: Option<&str>) -> Result<TrustedKeys, SignatureError> {
    let tree = list_tree(repo, trust_ref.unwrap_or(DEFAULT_TRUST_REF)).map_err(SignatureError::Read)?;
    let Some(entry) = tree.into_iter().find(|entry| entry.path == KEY_FILE && entry.mode != "160000") else {
        return TrustedKeys::from_key_file("");
    };
    let blobs = read_blobs(repo, &[entry.oid]).map_err(SignatureError::Read)?;
    TrustedKeys::from_key_file(&String::from_utf8_lossy(&blobs.concat()))
}
