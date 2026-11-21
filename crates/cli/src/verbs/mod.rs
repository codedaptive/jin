//! verbs: each verb from its arguments to an answer (stdout, stderr, exit code).
mod answer;
mod answer_from_report;
mod dispatch;
mod help_text;
mod seam_answer;
mod verb_checks;
mod verb_proven;
mod verb_run;
mod verb_status;

pub use answer::Answer;
pub use answer_from_report::answer_from_report;
pub use dispatch::dispatch;
pub use help_text::help_text;
pub use seam_answer::seam_answer;
pub use verb_checks::verb_checks;
pub use verb_proven::verb_proven;
pub use verb_run::verb_run;
pub use verb_status::verb_status;

#[cfg(test)]
mod answer_from_report_tests;
#[cfg(test)]
mod dispatch_tests;
#[cfg(test)]
mod help_text_tests;
#[cfg(test)]
mod seam_answer_tests;
#[cfg(test)]
mod verb_checks_tests;
#[cfg(test)]
mod verb_proven_tests;
#[cfg(test)]
mod verb_run_tests;
#[cfg(test)]
mod verb_status_tests;
