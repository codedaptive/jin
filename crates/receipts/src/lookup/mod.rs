//! The lookup: which receipt answers a key, the newest that counts whatever its verdict, where a check stands on it
//! under its rules and the caller's narrowing (with the standing receipt's signature, and, for a signed check, only
//! validly signed receipts counting), whether its receipts disagree, and what changed since a receipt.

mod agreeing_older;
mod answer;
mod answer_on_platform;
mod change_kind;
mod changed_since;
mod check_answer;
mod check_rules;
mod check_rules_of;
mod counts_for_check;
mod counts_for_key;
mod dispute;
mod dispute_among;
mod dispute_for_check;
mod disputed_tests;
mod file_change;
mod missing_platforms;
mod narrowing;
mod newest_by_platform;
mod newest_counting;
mod signed_standing;
mod signed_standing_for_key;
mod standing;
mod standing_for_key;
mod started_order;
mod undisputed_failure;

pub(crate) use agreeing_older::agreeing_older;
pub use answer::Answer;
pub use answer_on_platform::answer_on_platform;
pub use change_kind::ChangeKind;
pub use changed_since::changed_since;
pub use check_answer::CheckAnswer;
pub use check_rules::CheckRules;
pub use check_rules_of::check_rules_of;
pub(crate) use counts_for_check::counts_for_check;
pub(crate) use counts_for_key::counts_for_key;
pub use dispute::Dispute;
pub(crate) use dispute_among::dispute_among;
pub use dispute_for_check::dispute_for_check;
pub use disputed_tests::disputed_tests;
pub use file_change::FileChange;
pub(crate) use missing_platforms::missing_platforms;
pub use narrowing::Narrowing;
pub(crate) use newest_by_platform::newest_by_platform;
pub use newest_counting::newest_counting;
pub use signed_standing::SignedStanding;
pub use signed_standing_for_key::signed_standing_for_key;
pub use standing::Standing;
pub use standing_for_key::standing_for_key;
pub(crate) use started_order::started_order;
pub(crate) use undisputed_failure::undisputed_failure;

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
mod agreeing_older_tests;
#[cfg(test)]
mod answer_on_platform_tests;
#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod change_kind_tests;
#[cfg(test)]
mod changed_since_tests;
#[cfg(test)]
mod check_rules_of_tests;
#[cfg(test)]
mod counts_for_check_tests;
#[cfg(test)]
mod counts_for_key_tests;
#[cfg(test)]
mod dispute_among_tests;
#[cfg(test)]
mod dispute_for_check_tests;
#[cfg(test)]
mod disputed_tests_tests;
#[cfg(test)]
mod file_change_tests;
#[cfg(test)]
mod missing_platforms_tests;
#[cfg(test)]
mod narrowing_tests;
#[cfg(test)]
mod newest_by_platform_tests;
#[cfg(test)]
mod newest_counting_tests;
#[cfg(test)]
mod signed_standing_for_key_tests;
#[cfg(test)]
mod standing_for_key_tests;
#[cfg(test)]
mod started_order_tests;
#[cfg(test)]
mod undisputed_failure_tests;
