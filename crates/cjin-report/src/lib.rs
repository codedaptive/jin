mod bound_left;
pub use bound_left::BoundLeft;
mod add_bound_left;
#[cfg(test)]
mod add_bound_left_tests;
mod bound_left_work;
#[cfg(test)]
mod bound_left_work_tests;
mod add_fault;
mod add_finding;
mod add_late_fault;
mod add_slower_path;
mod add_unread_line;
#[cfg(test)]
mod add_unread_line_tests;
mod faults_outrank;
mod is_late;
#[cfg(test)]
mod is_late_tests;
mod late_fault;
mod slower_path;
mod slower_reason;
mod slower_reason_tool;
mod slower_reason_word;
pub use late_fault::LateFault;
pub use slower_path::SlowerPath;
pub use slower_reason::SlowerReason;
#[cfg(test)]
mod add_fault_tests;
#[cfg(test)]
mod add_finding_tests;
#[cfg(test)]
mod add_late_fault_tests;
#[cfg(test)]
mod add_slower_path_tests;
#[cfg(test)]
mod faults_outrank_tests;
#[cfg(test)]
mod late_fault_tests;
#[cfg(test)]
mod slower_reason_tool_tests;
#[cfg(test)]
mod slower_reason_word_tests;
mod check_deadline;
mod feedback;
pub use feedback::Feedback;
pub use check_deadline::CheckDeadline;
use cjin_cases::bound_message;
mod json;
mod not_kept;
mod tail;
mod not_kept_reason;
mod ran;
mod ran_line;
mod answer_line;
#[cfg(test)]
mod answer_line_tests;
mod first_stop;
mod real_stop;
#[cfg(test)]
mod real_stop_tests;
mod failed;
#[cfg(test)]
mod failed_tests;
#[cfg(test)]
mod ran_line_tests;
#[cfg(test)]
mod first_stop_tests;
mod run_why;
mod why_lines;
mod set_aside_line;
#[cfg(test)]
mod set_aside_line_tests;
pub use set_aside_line::set_aside_line;
pub use not_kept::NotKept;
pub use not_kept_reason::NotKeptReason;
pub use ran::Ran;
mod stop_kind;
pub use stop_kind::StopKind;
mod stop_kind_is_ending;
#[cfg(test)]
mod stop_kind_is_ending_tests;
mod stop_kind_is_real;
#[cfg(test)]
mod stop_kind_is_real_tests;
mod skipped;
mod complete_ending;
#[cfg(test)]
mod complete_ending_held_tests;
#[cfg(test)]
mod complete_ending_tests;
mod hold_ending;
#[cfg(test)]
mod hold_ending_tests;
mod remove_finding;
#[cfg(test)]
mod remove_finding_tests;
mod saveable_work;
#[cfg(test)]
mod saveable_work_tests;
mod ending_faults;
#[cfg(test)]
mod ending_faults_tests;
mod ending_held;
#[cfg(test)]
mod ending_held_tests;
mod ending_starts;
mod kept_clause;
#[cfg(test)]
mod kept_clause_tests;
mod kept_line;
#[cfg(test)]
mod kept_line_tests;
mod repeat_said;
#[cfg(test)]
mod repeat_said_tests;
mod told_ending;
#[cfg(test)]
mod told_ending_tests;
mod told_stop_line;
#[cfg(test)]
mod told_stop_line_tests;
mod told_not_kept_line;
pub use told_not_kept_line::told_not_kept_line;
#[cfg(test)]
mod told_not_kept_line_tests;
mod is_told_line;
#[cfg(test)]
mod is_told_line_tests;
pub use is_told_line::is_told_line;
mod dependents_ending;
#[cfg(test)]
mod dependents_ending_tests;
mod uncollected_line;
#[cfg(test)]
mod uncollected_line_tests;
pub use uncollected_line::uncollected_line;
mod unreadable_kind;
pub use unreadable_kind::UnreadableKind;
mod unreadable_line;
#[cfg(test)]
mod unreadable_line_tests;
mod shown_findings;
#[cfg(test)]
mod shown_findings_tests;
mod shown_refusal;
#[cfg(test)]
mod shown_refusal_tests;
mod unkept_is_ending;
mod keep_first_unkept_line;
#[cfg(test)]
mod keep_first_unkept_line_tests;
mod work_stopped;
#[cfg(test)]
mod work_stopped_tests;
pub use unreadable_line::unreadable_line;
pub use ending_starts::ENDING_STARTS;
pub use kept_clause::kept_clause;
pub use kept_line::kept_line;
pub use repeat_said::repeat_said;
pub use told_stop_line::told_stop_line;
#[cfg(test)]
mod json_tests;
#[cfg(test)]
mod text_tests;
#[cfg(test)]
mod tail_tests;
pub mod finish;
#[cfg(test)]
mod finish_tests;

mod answer;
mod reason_json;
mod reason_suffix;
mod report;
mod text;
pub use answer::Answer;
pub use report::Report;
use reason_suffix::reason_suffix;

fn result_id(id: &str) -> Option<&str> {
    (!id.is_empty()).then_some(id)
}
