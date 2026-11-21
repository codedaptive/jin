//! The key a receipt answers for: the covered-code hash and the check's definition hash, nothing else.

mod definition_hash;
mod key_error;
mod make_key;
mod receipt_key;

pub use definition_hash::DefinitionHash;
pub use key_error::KeyError;
pub use make_key::make_key;
pub use receipt_key::ReceiptKey;

#[cfg(test)]
mod key_error_tests;
#[cfg(test)]
mod make_key_tests;
#[cfg(test)]
mod receipt_key_tests;
