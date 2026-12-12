//! report: the facts of one answer, and their plain and JSON forms.
mod age_text;
mod check_detail;
mod check_json;
mod check_lines;
mod check_report;
mod clean_json;
mod clean_plain;
mod disputed_tests_text;
mod other_receipt;
mod failing_test;
mod listing_fix;
mod log_not_here;
mod log_tail;
mod log_unreadable;
mod mismatch_text;
mod number_json;
mod number_text;
mod past_number;
mod problem;
mod problem_line;
mod render_json;
mod render_plain;
mod reproduce_json;
mod reproduce_plain;
mod reproduce_report;
#[allow(clippy::module_inception)]
mod report;
mod summary_line;
mod test_counts;
mod unseen_fix;
mod verdict;
mod verdict_word;

pub use age_text::age_text;
pub use check_json::check_json;
pub use check_lines::check_lines;
pub use check_report::CheckReport;
pub use clean_json::clean_json;
pub use clean_plain::clean_plain;
pub use disputed_tests_text::disputed_tests_text;
pub use failing_test::FailingTest;
pub(crate) use listing_fix::LISTING_FIX;
pub use log_not_here::log_not_here;
pub use log_tail::log_tail;
pub use log_unreadable::log_unreadable;
pub use mismatch_text::mismatch_text;
pub use number_json::number_json;
pub use number_text::number_text;
pub use other_receipt::OtherReceipt;
pub use past_number::PastNumber;
pub use problem::Problem;
pub use problem_line::problem_line;
pub use render_json::render_json;
pub use render_plain::render_plain;
pub use reproduce_json::reproduce_json;
pub use reproduce_plain::reproduce_plain;
pub use reproduce_report::ReproduceReport;
pub use report::Report;
pub use summary_line::summary_line;
pub use test_counts::TestCounts;
pub use unseen_fix::unseen_fix;
pub use verdict::Verdict;
pub use verdict_word::verdict_word;

#[cfg(test)]
mod age_text_tests;
#[cfg(test)]
mod check_detail_tests;
#[cfg(test)]
mod check_json_tests;
#[cfg(test)]
mod check_lines_tests;
#[cfg(test)]
mod clean_json_tests;
#[cfg(test)]
mod clean_plain_tests;
#[cfg(test)]
mod disputed_tests_text_tests;
#[cfg(test)]
mod log_not_here_tests;
#[cfg(test)]
mod log_tail_tests;
#[cfg(test)]
mod log_unreadable_tests;
#[cfg(test)]
mod mismatch_text_tests;
#[cfg(test)]
mod number_json_tests;
#[cfg(test)]
mod number_text_tests;
#[cfg(test)]
mod problem_line_tests;
#[cfg(test)]
mod render_json_tests;
#[cfg(test)]
mod render_plain_tests;
#[cfg(test)]
mod reproduce_json_tests;
#[cfg(test)]
mod reproduce_plain_tests;
#[cfg(test)]
mod summary_line_tests;
#[cfg(test)]
mod unseen_fix_tests;
#[cfg(test)]
mod verdict_tests;
#[cfg(test)]
mod verdict_word_tests;
