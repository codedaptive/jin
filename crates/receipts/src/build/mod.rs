//! The build signature: the key a build derives from its own name, the HMAC-SHA-256 it makes over a receipt's id
//! (which hashes the receipt's whole text without `id` and `signature`) and whether a receipt's signature was made by
//! the build it names. The key is public by design: the signature tells receipts made by a given build from others,
//! it does not prove who made them.

mod build_key;
mod hmac_sha256;
mod sign;
mod signature_valid;

pub use build_key::build_key;
use hmac_sha256::hmac_sha256;
pub use sign::sign;
pub use signature_valid::signature_valid;

#[cfg(test)]
mod build_key_tests;
#[cfg(test)]
mod hmac_sha256_tests;
#[cfg(test)]
mod sign_tests;
#[cfg(test)]
mod signature_valid_tests;
