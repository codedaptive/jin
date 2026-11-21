//! The receipt: its parts, its JSON text and id, the sealed file and reading one back.

mod check_part;
mod code_part;
mod failing_test;
mod id_of_text;
mod key_of;
mod log_part;
mod outcome;
mod read_receipt_file;
// The file is named after the type it holds; the module of that name is allowed.
#[allow(clippy::module_inception)]
mod receipt;
mod receipt_file_error;
mod receipt_from_bytes;
mod receipt_id;
mod receipt_text_without_id;
mod receipt_value;
mod run_scope;
mod seal_receipt;
mod sealed_receipt;
mod stored_receipt;
mod tests_part;
mod time_part;
mod value_text_without_id;
mod verdict;
mod verdict_answers;
mod verdict_label;

pub use check_part::CheckPart;
pub use code_part::CodePart;
pub use failing_test::FailingTest;
use id_of_text::id_of_text;
pub(crate) use id_of_text::ID_DIGITS;
pub use key_of::key_of;
pub use log_part::LogPart;
pub use outcome::Outcome;
pub use read_receipt_file::read_receipt_file;
pub use receipt::Receipt;
pub use receipt_file_error::ReceiptFileError;
pub(crate) use receipt_from_bytes::receipt_from_bytes;
pub use receipt_id::receipt_id;
pub use receipt_text_without_id::receipt_text_without_id;
use receipt_value::receipt_value;
pub use run_scope::RunScope;
pub use seal_receipt::seal_receipt;
pub use sealed_receipt::SealedReceipt;
pub use stored_receipt::StoredReceipt;
pub use tests_part::TestsPart;
pub use time_part::TimePart;
use value_text_without_id::value_text_without_id;
pub use verdict::Verdict;
pub use verdict_answers::verdict_answers;
pub use verdict_label::verdict_label;

#[cfg(test)]
mod fixture_receipt;

#[cfg(test)]
mod check_part_tests;
#[cfg(test)]
mod code_part_tests;
#[cfg(test)]
mod failing_test_tests;
#[cfg(test)]
mod id_of_text_tests;
#[cfg(test)]
mod key_of_tests;
#[cfg(test)]
mod log_part_tests;
#[cfg(test)]
mod outcome_tests;
// Tests on real files, processes or the clock run in the integration group: their module name ends in
// `integration`, which the unit run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "read_receipt_file_tests.rs"]
mod read_receipt_file_integration;
#[cfg(test)]
mod receipt_file_error_tests;
#[cfg(test)]
mod receipt_from_bytes_tests;
#[cfg(test)]
mod receipt_id_tests;
#[cfg(test)]
mod receipt_tests;
#[cfg(test)]
mod receipt_text_without_id_tests;
#[cfg(test)]
mod receipt_value_tests;
#[cfg(test)]
mod run_scope_tests;
#[cfg(test)]
mod seal_receipt_tests;
#[cfg(test)]
mod sealed_receipt_tests;
#[cfg(test)]
mod stored_receipt_tests;
#[cfg(test)]
mod tests_part_tests;
#[cfg(test)]
mod time_part_tests;
#[cfg(test)]
mod value_text_without_id_tests;
#[cfg(test)]
mod verdict_answers_tests;
#[cfg(test)]
mod verdict_label_tests;
#[cfg(test)]
mod verdict_tests;
