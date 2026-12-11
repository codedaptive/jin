//! savings: the tokens-saved count, the session ledger that credits each receipt once, its line, its JSON, its
//! switch and its log line; the values of the user's config file; and the record of runs, its line and the stats
//! `ccjin stats` reads from it (spec s16).
mod claim_credit;
mod config_value;
mod counted_runs;
mod repository_name;
mod run_count;
mod runs_call;
mod runs_check;
mod runs_checks_from;
mod runs_line;
mod saved_json;
#[allow(clippy::module_inception)]
mod savings;
mod savings_from;
mod savings_line;
mod savings_line_on;
mod savings_log_line;
mod savings_switch;
mod stats;
mod stats_from;
mod stats_totals;
mod tokens_for_chars;
mod tokens_saved_from;
mod unix_from_rfc3339;
mod utc_rfc3339;
mod wall_union_ms;

pub use claim_credit::claim_credit;
pub use config_value::config_value;
pub use counted_runs::counted_runs;
pub use repository_name::repository_name;
pub use run_count::RunCount;
pub use runs_call::RunsCall;
pub use runs_check::RunsCheck;
pub use runs_checks_from::runs_checks_from;
pub use runs_line::runs_line;
pub use saved_json::saved_json;
pub use savings::Savings;
pub use savings_from::savings_from;
pub use savings_line::savings_line;
pub use savings_line_on::savings_line_on;
pub use savings_log_line::savings_log_line;
pub use savings_switch::savings_switch;
pub use stats::Stats;
pub use stats_from::stats_from;
pub use stats_totals::StatsTotals;
pub use tokens_for_chars::tokens_for_chars;
pub use tokens_saved_from::tokens_saved_from;
pub use unix_from_rfc3339::unix_from_rfc3339;
pub use utc_rfc3339::utc_rfc3339;
pub use wall_union_ms::wall_union_ms;

#[cfg(test)]
mod repository_name_tests;
#[cfg(test)]
mod runs_checks_from_tests;
#[cfg(test)]
mod runs_line_tests;
#[cfg(test)]
mod stats_from_tests;
#[cfg(test)]
mod unix_from_rfc3339_tests;
#[cfg(test)]
mod wall_union_ms_tests;
#[cfg(test)] mod integration;
#[cfg(test)]
mod config_value_tests;
#[cfg(test)]
mod counted_runs_tests;
#[cfg(test)]
mod saved_json_tests;
#[cfg(test)]
mod savings_from_tests;
#[cfg(test)]
mod savings_line_tests;
#[cfg(test)]
mod savings_line_on_tests;
#[cfg(test)]
mod savings_log_line_tests;
#[cfg(test)]
mod savings_switch_tests;
#[cfg(test)]
mod tokens_for_chars_tests;
#[cfg(test)]
mod tokens_saved_from_tests;
#[cfg(test)]
mod utc_rfc3339_tests;
