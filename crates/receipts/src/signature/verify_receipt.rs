use minisign_verify::{Error, Signature};

use super::{SignatureStatus, TrustedKeys};

/// What a receipt's `.minisig` shows: `signature` is the file's bytes, `None` when the receipt has none.
///
/// The signature names its key by id, so each trusted key is tried in turn: a key with another id is passed over, and
/// the first key with that id decides. No trusted key with that id is an untrusted key.
pub fn verify_receipt(keys: &TrustedKeys, receipt: &[u8], signature: Option<&[u8]>) -> SignatureStatus {
    let Some(signature) = signature else {
        return SignatureStatus::Unsigned;
    };
    let Ok(text) = std::str::from_utf8(signature) else {
        return SignatureStatus::Bad("the signature file is not UTF-8".into());
    };
    let signature = match Signature::decode(text) {
        Ok(signature) => signature,
        Err(error) => return SignatureStatus::Bad(error.to_string()),
    };
    for key in &keys.keys {
        // Legacy (not prehashed) signatures, which older minisign writes, are allowed too: both kinds are an ed25519
        // signature by the key, over the receipt's bytes or over their BLAKE2b hash, so either shows the key signed them.
        match key.verify(receipt, &signature, true) {
            Ok(()) => return SignatureStatus::Valid,
            Err(Error::UnexpectedKeyId) => continue,
            Err(error) => return SignatureStatus::Bad(error.to_string()),
        }
    }
    SignatureStatus::UntrustedKey
}
