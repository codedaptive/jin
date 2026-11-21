//! Receipt signatures (spec s7 guard 4): the trusted public keys, read from git at a trusted ref, and the answer
//! for one receipt's `.minisig`.

mod read_trusted_keys;
mod signature_error;
mod signature_status;
mod trusted_keys;
mod verify_receipt;

pub use read_trusted_keys::read_trusted_keys;
pub use signature_error::SignatureError;
pub use signature_status::SignatureStatus;
pub use trusted_keys::TrustedKeys;
pub use verify_receipt::verify_receipt;

#[cfg(test)]
mod signature_error_tests;
#[cfg(test)]
mod signature_status_tests;
#[cfg(test)]
mod test_signer;
#[cfg(test)]
mod trusted_keys_tests;
#[cfg(test)]
mod verify_receipt_tests;

// Tests on real git run in the integration group: their module name ends in `integration`, which the unit run skips
// (scripts/test_one.sh).
#[cfg(test)]
#[path = "read_trusted_keys_tests.rs"]
mod read_trusted_keys_integration;
