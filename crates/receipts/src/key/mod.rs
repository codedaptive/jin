//! The key a receipt answers for: the covered-code hash and the check's definition hash, nothing else.

mod check_definition_hash;
mod check_definition_hash_with;
mod check_key;
mod definition_hash;
mod key_error;
mod make_key;
mod receipt_key;

pub use check_definition_hash::check_definition_hash;
pub use check_definition_hash_with::check_definition_hash_with;
pub use check_key::check_key;
pub use definition_hash::DefinitionHash;
pub use key_error::KeyError;
pub use make_key::make_key;
pub use receipt_key::ReceiptKey;

#[cfg(test)]
mod check_definition_hash_tests;
#[cfg(test)]
mod check_definition_hash_with_tests;
#[cfg(test)]
mod check_key_tests;
#[cfg(test)]
mod definition_hash_tests;
#[cfg(test)]
mod key_error_tests;
#[cfg(test)]
mod make_key_tests;
#[cfg(test)]
mod receipt_key_tests;
