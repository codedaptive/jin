//! savings: the tokens-saved count, the session ledger that credits each receipt once, its line, its JSON, its
//! switch and its log line (spec s16).
mod claim_credit;
mod counted_runs;
mod run_count;
mod saved_json;
#[allow(clippy::module_inception)]
mod savings;
mod savings_from;
mod savings_line;
mod savings_log_line;
mod savings_switch;
mod tokens_for_chars;
mod utc_rfc3339;

pub use claim_credit::claim_credit;
pub use counted_runs::counted_runs;
pub use run_count::RunCount;
pub use saved_json::saved_json;
pub use savings::Savings;
pub use savings_from::savings_from;
pub use savings_line::savings_line;
pub use savings_log_line::savings_log_line;
pub use savings_switch::savings_switch;
pub use tokens_for_chars::tokens_for_chars;
pub use utc_rfc3339::utc_rfc3339;

#[cfg(test)] mod integration;
#[cfg(test)]
mod counted_runs_tests;
#[cfg(test)]
mod saved_json_tests;
#[cfg(test)]
mod savings_from_tests;
#[cfg(test)]
mod savings_line_tests;
#[cfg(test)]
mod savings_log_line_tests;
#[cfg(test)]
mod savings_switch_tests;
#[cfg(test)]
mod tokens_for_chars_tests;
#[cfg(test)]
mod utc_rfc3339_tests;
