//! Receipt signatures (spec s7 guard 4): the trusted public keys, read from git at a trusted ref, the answer for one
//! receipt's `.minisig`, and the answers for every receipt in a check's shared folder; and the signing side: a new
//! password-encrypted key pair kept outside every working copy, the key loaded, and a receipt signed with it.

mod check_signatures;
mod key_path_allowed;
mod new_key_pair;
mod public_line;
mod read_trusted_keys;
mod receipt_signature;
mod sign_receipt;
mod signature_error;
mod signature_status;
mod signing_key;
mod signing_key_error;
mod trusted_keys;
mod verify_receipt;

pub use check_signatures::check_signatures;
pub use key_path_allowed::key_path_allowed;
pub use new_key_pair::new_key_pair;
pub use public_line::PublicLine;
pub use read_trusted_keys::read_trusted_keys;
pub use receipt_signature::ReceiptSignature;
pub use sign_receipt::sign_receipt;
pub use signature_error::SignatureError;
pub use signature_status::SignatureStatus;
pub use signing_key::SigningKey;
pub use signing_key_error::SigningKeyError;
pub use trusted_keys::TrustedKeys;
pub use verify_receipt::verify_receipt;

#[cfg(test)]
mod public_line_tests;
#[cfg(test)]
mod signature_error_tests;
#[cfg(test)]
mod signature_status_tests;
#[cfg(test)]
mod signing_key_error_tests;
#[cfg(test)]
pub(crate) mod test_signer;
#[cfg(test)]
mod trusted_keys_tests;
#[cfg(test)]
mod verify_receipt_tests;

// Tests on real git or real files run in the integration group: their module name ends in `integration`, which the
// unit run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "read_trusted_keys_tests.rs"]
mod read_trusted_keys_integration;
#[cfg(test)]
#[path = "check_signatures_tests.rs"]
mod check_signatures_integration;
#[cfg(test)]
#[path = "signing_key_tests.rs"]
mod signing_key_integration;
#[cfg(test)]
#[path = "sign_receipt_tests.rs"]
mod sign_receipt_integration;
#[cfg(test)]
#[path = "new_key_pair_tests.rs"]
mod new_key_pair_integration;
#[cfg(test)]
#[path = "key_path_allowed_tests.rs"]
mod key_path_allowed_integration;
