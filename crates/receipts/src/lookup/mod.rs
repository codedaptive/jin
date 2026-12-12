//! The lookup: which receipt answers a key or a reach run, where a check stands under its rules and the caller's
//! narrowing, the candidates a narrowing leaves, whether receipts disagree, and what changed since a receipt.
//! Past 150 lines: this bridge declares every lookup file and its sibling test; splitting it means moving the lookup
//! files into sub-folders, a change of its own.

mod admits_where_made;
mod agreeing_older;
mod answer;
mod answer_on_platform;
mod answers_whole_run;
mod caller_env_matches;
mod change_kind;
mod changed_files;
mod changed_since;
mod changed_since_digests;
mod check_answer;
mod check_rules;
mod check_rules_of;
mod counts_for_check;
mod counts_for_key;
mod differing_caller_env;
mod dispute;
mod dispute_among;
mod dispute_for_check;
mod disputed_tests;
mod file_change;
mod flaky_counts;
mod missing_platforms;
mod narrowed_candidates;
mod narrowed_for_platforms;
mod narrowing;
mod narrowing_admits;
mod newest_by_platform;
mod newest_counting;
mod on_here_platform;
mod outside_matches;
mod reach_answer;
mod reach_counts;
mod class;
mod class_of;
mod replaced_ids;
mod standing;
mod standing_for_key;
mod started_order;
mod undisputed_failure;
mod unmatched_for_key;
mod whole_check_receipt;

pub(crate) use admits_where_made::admits_where_made;
pub(crate) use agreeing_older::agreeing_older;
pub use answer::Answer;
pub use answer_on_platform::answer_on_platform;
pub(crate) use answers_whole_run::answers_whole_run;
pub(crate) use caller_env_matches::caller_env_matches;
pub use change_kind::ChangeKind;
pub use changed_files::ChangedFiles;
pub use changed_since::changed_since;
pub use changed_since_digests::changed_since_digests;
pub use check_answer::CheckAnswer;
pub use check_rules::CheckRules;
pub use check_rules_of::check_rules_of;
pub(crate) use counts_for_check::counts_for_check;
pub(crate) use counts_for_key::counts_for_key;
pub use differing_caller_env::differing_caller_env;
pub use dispute::Dispute;
pub(crate) use dispute_among::dispute_among;
pub use dispute_for_check::dispute_for_check;
pub use disputed_tests::disputed_tests;
pub use file_change::FileChange;
pub use flaky_counts::flaky_counts;
pub(crate) use missing_platforms::missing_platforms;
pub use narrowed_candidates::narrowed_candidates;
pub use narrowed_for_platforms::narrowed_for_platforms;
pub use narrowing::Narrowing;
pub(crate) use narrowing_admits::narrowing_admits;
pub(crate) use newest_by_platform::newest_by_platform;
pub use newest_counting::newest_counting;
pub(crate) use on_here_platform::on_here_platform;
pub(crate) use outside_matches::outside_matches;
pub use reach_answer::reach_answer;
pub(crate) use reach_counts::reach_counts;
pub(crate) use class::Class;
pub(crate) use class_of::class_of;
pub(crate) use replaced_ids::replaced_ids;
pub use standing::Standing;
pub use standing_for_key::standing_for_key;
pub(crate) use started_order::started_order;
pub(crate) use undisputed_failure::undisputed_failure;
pub use unmatched_for_key::unmatched_for_key;
pub use whole_check_receipt::whole_check_receipt;

#[cfg(test)]
mod fixtures;
#[cfg(test)]
use fixtures::{fixture_base, fixture_key, fixture_reach, fixture_receipt, fixture_stored};

#[cfg(test)]
mod admits_where_made_tests;
#[cfg(test)]
mod agreeing_older_tests;
#[cfg(test)]
mod answer_on_platform_tests;
#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod answers_whole_run_tests;
#[cfg(test)]
mod caller_env_matches_tests;
#[cfg(test)]
mod change_kind_tests;
#[cfg(test)]
mod changed_since_digests_tests;
#[cfg(test)]
mod changed_since_tests;
#[cfg(test)]
mod check_rules_of_tests;
#[cfg(test)]
mod counts_for_check_tests;
#[cfg(test)]
mod counts_for_key_tests;
#[cfg(test)]
mod differing_caller_env_tests;
#[cfg(test)]
mod dispute_among_tests;
#[cfg(test)]
mod dispute_for_check_tests;
#[cfg(test)]
mod disputed_tests_tests;
#[cfg(test)]
mod file_change_tests;
#[cfg(test)]
mod flaky_counts_tests;
#[cfg(test)]
mod missing_platforms_tests;
#[cfg(test)]
mod narrowed_candidates_tests;
#[cfg(test)]
mod narrowed_for_platforms_tests;
#[cfg(test)]
mod narrowing_admits_tests;
#[cfg(test)]
mod narrowing_tests;
#[cfg(test)]
mod newest_by_platform_tests;
#[cfg(test)]
mod newest_counting_tests;
#[cfg(test)]
mod on_here_platform_tests;
#[cfg(test)]
mod outside_matches_tests;
#[cfg(test)]
mod reach_answer_tests;
#[cfg(test)]
mod reach_counts_tests;
#[cfg(test)]
mod class_of_tests;
#[cfg(test)]
mod replaced_ids_tests;
#[cfg(test)]
mod standing_for_key_tests;
#[cfg(test)]
mod started_order_tests;
#[cfg(test)]
mod undisputed_failure_tests;
#[cfg(test)]
mod unmatched_for_key_tests;
#[cfg(test)]
mod whole_check_receipt_tests;
