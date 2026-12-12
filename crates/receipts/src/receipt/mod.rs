//! The receipt: its parts, its JSON text and id, the sealed file and reading one back; a receipt kept without its
//! covered files (`ReceiptHead`) and reading one receipt's files back (`receipt_files`); the full receipt with the
//! parts added after milestone 1 (numbers, reproduces, replaces, settles, skipped names, not counted), its JSON text
//! written and read through a mirror of the milestone-1 layout, sealed and read the same way; either sealed by a
//! build and signed; a reach run's member and the scope of a receipt read from the directory or a commit; the word
//! for each of a receipt's times and its text, and the times it answers.
//! Over 150 lines: a bridge that only declares, mounts and re-exports this folder's files.

mod check_part;
mod checked_receipt_value;
mod code_part;
mod code_size;
mod deserialize_full_receipt;
mod deserialize_receipt;
mod duration_word;
mod duration_word_text;
mod durations;
mod failing_test;
mod from_checked_value;
mod full_receipt;
mod full_receipt_from_bytes;
mod full_receipt_text;
mod id_matches_text;
mod id_of_text;
mod key_of;
mod log_part;
mod log_part_chunked;
mod log_part_from_path;
mod normalise_times;
mod not_finite;
mod number;
mod outcome;
mod outside_entry;
mod outside_state;
mod present;
mod reach;
mod read_full_receipt_file;
mod read_receipt_file;
// The file is named after the type it holds; the module of that name is allowed.
#[allow(clippy::module_inception)]
mod receipt;
mod receipt_and_replaces_from_bytes;
mod receipt_file_error;
mod receipt_files;
mod receipt_from_bytes;
mod receipt_head;
mod receipt_head_from_bytes;
mod receipt_id;
mod receipt_mirror;
#[cfg(test)]
mod receipt_text_parses;
mod receipt_text_without_id;
mod receipt_times;
mod receipt_value;
mod repeated;
mod replaces_of;
mod reproduces_part;
mod run_scope;
mod seal_full_receipt;
mod seal_full_receipt_built;
mod seal_receipt;
mod seal_receipt_built;
mod sealed_receipt;
mod serialize_full_receipt;
mod serialize_receipt;
mod shared_scope;
mod stored_receipt;
mod tests_part;
mod tests_text;
mod tests_text_from_part;
mod tests_text_into_part;
mod time_text;
mod time_answer;
mod time_part;
mod value_text_without_id;
mod value_with_unique_keys;
mod verdict;
mod verdict_answers;
mod verdict_label;

pub use check_part::CheckPart;
use checked_receipt_value::checked_receipt_value;
pub use code_part::CodePart;
pub use code_size::CodeSize;
pub use duration_word::DurationWord;
pub use duration_word_text::duration_word_text;
pub use durations::Durations;
pub use failing_test::FailingTest;
use from_checked_value::from_checked_value;
pub use full_receipt::FullReceipt;
use full_receipt_from_bytes::full_receipt_from_bytes;
pub(crate) use id_matches_text::id_matches_text;
pub(crate) use id_of_text::id_of_text;
pub(crate) use id_of_text::ID_DIGITS;
pub use key_of::key_of;
pub use log_part::LogPart;
pub(crate) use log_part_chunked::{log_part_chunked, LOG_CHUNK};
pub use log_part_from_path::log_part_from_path;
use normalise_times::normalise_times;
pub use not_finite::NotFinite;
pub use number::Number;
pub use outcome::Outcome;
pub use outside_entry::OutsideEntry;
pub use outside_state::OutsideState;
pub use reach::Reach;
pub use read_full_receipt_file::read_full_receipt_file;
pub use read_receipt_file::read_receipt_file;
pub use receipt::Receipt;
pub(crate) use receipt_and_replaces_from_bytes::receipt_and_replaces_from_bytes;
pub use receipt_file_error::ReceiptFileError;
pub use receipt_files::receipt_files;
pub(crate) use receipt_from_bytes::receipt_from_bytes;
pub use receipt_head::ReceiptHead;
pub(crate) use receipt_head_from_bytes::receipt_head_from_bytes;
pub use receipt_id::receipt_id;
#[cfg(test)]
pub(crate) use receipt_text_parses::RECEIPT_TEXT_PARSES;
pub use receipt_text_without_id::receipt_text_without_id;
pub use receipt_times::receipt_times;
use receipt_value::receipt_value;
pub use repeated::Repeated;
use replaces_of::replaces_of;
pub use reproduces_part::ReproducesPart;
pub use run_scope::RunScope;
pub use seal_full_receipt::seal_full_receipt;
pub use seal_full_receipt_built::seal_full_receipt_built;
pub use seal_receipt::seal_receipt;
pub use seal_receipt_built::seal_receipt_built;
pub use sealed_receipt::SealedReceipt;
pub(crate) use shared_scope::shared_scope;
pub use stored_receipt::StoredReceipt;
pub use tests_part::TestsPart;
pub use time_answer::TimeAnswer;
pub use time_part::TimePart;
pub(crate) use value_text_without_id::value_text_without_id;
use value_with_unique_keys::value_with_unique_keys;
pub use verdict::Verdict;
pub use verdict_answers::verdict_answers;
pub use verdict_label::verdict_label;

#[cfg(test)]
mod fixture_receipt;
#[cfg(test)]
mod legacy_with_files;
#[cfg(test)]
pub(crate) use legacy_with_files::legacy_with_files;

#[cfg(test)]
mod check_part_tests;
#[cfg(test)]
mod checked_receipt_value_tests;
#[cfg(test)]
mod code_part_tests;
#[cfg(test)]
mod code_size_tests;
#[cfg(test)]
mod duration_word_tests;
#[cfg(test)]
mod duration_word_text_tests;
#[cfg(test)]
mod deserialize_receipt_tests;
#[cfg(test)]
mod durations_tests;
#[cfg(test)]
mod failing_test_tests;
#[cfg(test)]
mod from_checked_value_tests;
#[cfg(test)]
mod full_receipt_from_bytes_tests;
#[cfg(test)]
mod full_receipt_tests;
#[cfg(test)]
mod id_matches_text_tests;
#[cfg(test)]
mod id_of_text_tests;
#[cfg(test)]
mod key_of_tests;
#[cfg(test)]
mod log_part_chunked_tests;
// Reads a real file, so it runs in the integration group (its module name ends in `integration`).
#[cfg(test)]
#[path = "log_part_from_path_tests.rs"]
mod log_part_from_path_integration;
#[cfg(test)]
mod log_part_tests;
#[cfg(test)]
mod normalise_times_tests;
#[cfg(test)]
mod not_finite_tests;
#[cfg(test)]
mod number_tests;
#[cfg(test)]
mod outcome_tests;
#[cfg(test)]
mod outside_entry_tests;
#[cfg(test)]
mod outside_state_tests;
#[cfg(test)]
mod present_tests;
#[cfg(test)]
mod reach_tests;
// Tests on real files, processes or the clock run in the integration group: their module name ends in
// `integration`, which the unit run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "read_receipt_file_tests.rs"]
mod read_receipt_file_integration;
#[cfg(test)]
mod receipt_and_replaces_from_bytes_tests;
#[cfg(test)]
mod receipt_file_error_tests;
#[cfg(test)]
#[path = "receipt_files_tests.rs"]
mod receipt_files_integration;
#[cfg(test)]
mod receipt_from_bytes_tests;
#[cfg(test)]
mod receipt_head_from_bytes_tests;
#[cfg(test)]
mod receipt_head_tests;
#[cfg(test)]
mod receipt_id_tests;
#[cfg(test)]
mod receipt_mirror_tests;
#[cfg(test)]
mod receipt_tests;
#[cfg(test)]
mod receipt_text_without_id_tests;
#[cfg(test)]
mod receipt_times_tests;
#[cfg(test)]
mod receipt_value_tests;
#[cfg(test)]
mod repeated_tests;
#[cfg(test)]
mod replaces_of_tests;
#[cfg(test)]
mod reproduces_part_tests;
#[cfg(test)]
mod run_scope_tests;
#[cfg(test)]
mod seal_full_receipt_built_tests;
#[cfg(test)]
mod seal_full_receipt_tests;
#[cfg(test)]
mod seal_receipt_built_tests;
#[cfg(test)]
mod seal_receipt_tests;
#[cfg(test)]
mod sealed_receipt_tests;
#[cfg(test)]
mod serialize_receipt_tests;
#[cfg(test)]
mod shared_scope_tests;
#[cfg(test)]
mod stored_receipt_tests;
#[cfg(test)]
mod tests_part_tests;
#[cfg(test)]
mod tests_text_from_part_tests;
#[cfg(test)]
mod tests_text_into_part_tests;
#[cfg(test)]
mod tests_text_tests;
#[cfg(test)]
mod time_part_tests;
#[cfg(test)]
mod time_text_tests;
#[cfg(test)]
mod value_text_without_id_tests;
#[cfg(test)]
mod value_with_unique_keys_tests;
#[cfg(test)]
mod verdict_answers_tests;
#[cfg(test)]
mod verdict_label_tests;
#[cfg(test)]
mod verdict_tests;
