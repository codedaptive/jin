//! The lookup: which receipt answers a key, and what changed since a receipt.

mod answer;
mod answer_for_key;
mod change_kind;
mod changed_since;
mod counts_for_key;
mod file_change;

pub use answer::Answer;
pub use answer_for_key::answer_for_key;
pub use change_kind::ChangeKind;
pub use changed_since::changed_since;
pub(crate) use counts_for_key::counts_for_key;
pub use file_change::FileChange;

#[cfg(test)]
mod fixture_key;
#[cfg(test)]
mod fixture_receipt;
#[cfg(test)]
mod fixture_stored;
#[cfg(test)]
use fixture_key::fixture_key;
#[cfg(test)]
use fixture_receipt::fixture_receipt;
#[cfg(test)]
use fixture_stored::fixture_stored;

#[cfg(test)]
mod answer_for_key_tests;
#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod change_kind_tests;
#[cfg(test)]
mod changed_since_tests;
#[cfg(test)]
mod counts_for_key_tests;
#[cfg(test)]
mod file_change_tests;
