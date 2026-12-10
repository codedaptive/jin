//! verbs: each verb from its arguments to an answer (stdout, stderr, exit code).
mod answer;
mod answer_from_report;
mod command_words;
mod cover_takes_in;
mod dispatch;
mod help_text;
mod init_changed;
mod init_json;
mod init_next;
mod init_plain;
mod learn_report;
mod no_check_file_at_reply;
mod no_check_file_reply;
mod nothing_answers;
mod seam_answer;
mod shape_word;
mod show_json;
mod show_not_answering;
mod show_others;
mod show_plain;
mod show_standing;
mod show_test_list;
mod show_unmatched;
mod stats_json;
mod stats_plain;
mod usage_answer;
mod verb_checks;
mod verb_clean;
mod verb_init;
mod verb_install;
mod verb_learn;
mod verb_proven;
mod verb_reproduce;
mod verb_run;
mod verb_show;
mod verb_stats;
mod verb_status;
mod verb_uninstall;

pub use answer::Answer;
pub use answer_from_report::answer_from_report;
pub use dispatch::dispatch;
pub use help_text::help_text;
pub(crate) use nothing_answers::nothing_answers;
pub use seam_answer::seam_answer;
pub use show_json::show_json;
pub(crate) use show_not_answering::show_not_answering;
pub(crate) use show_others::show_others;
pub use show_plain::show_plain;
pub(crate) use show_standing::show_standing;
pub use show_test_list::show_test_list;
pub(crate) use show_unmatched::show_unmatched;
pub(crate) use stats_json::stats_json;
pub(crate) use stats_plain::stats_plain;
pub(crate) use usage_answer::usage_answer;
pub use verb_checks::verb_checks;
pub use verb_clean::verb_clean;
pub use verb_init::verb_init;
pub use verb_install::verb_install;
pub use verb_learn::verb_learn;
pub use verb_proven::verb_proven;
pub use verb_reproduce::verb_reproduce;
pub use verb_run::verb_run;
pub use verb_show::verb_show;
pub use verb_stats::verb_stats;
pub use verb_status::verb_status;
pub use verb_uninstall::verb_uninstall;

#[cfg(test)]
mod answer_from_report_tests;
#[cfg(test)]
mod command_words_tests;
#[cfg(test)]
mod cover_takes_in_tests;
#[cfg(test)]
mod dispatch_tests;
#[cfg(test)]
mod help_text_tests;
#[cfg(test)]
mod init_changed_tests;
#[cfg(test)]
mod init_json_tests;
#[cfg(test)]
mod init_next_tests;
#[cfg(test)]
mod init_plain_tests;
#[cfg(test)]
mod no_check_file_at_reply_tests;
#[cfg(test)]
mod no_check_file_reply_tests;
#[cfg(test)]
mod nothing_answers_tests;
#[cfg(test)]
mod seam_answer_tests;
#[cfg(test)]
mod seam_answer_unreadable_tests;
#[cfg(test)]
mod shape_word_tests;
#[cfg(test)]
mod show_fixture;
#[cfg(test)]
mod show_json_tests;
#[cfg(test)]
mod show_not_answering_tests;
#[cfg(test)]
mod show_others_tests;
#[cfg(test)]
mod show_plain_tests;
#[cfg(test)]
mod show_standing_tests;
#[cfg(test)]
mod show_test_list_tests;
#[cfg(test)]
mod show_unmatched_tests;
#[cfg(test)]
mod stats_json_tests;
#[cfg(test)]
mod stats_plain_tests;
#[cfg(test)]
mod verb_stats_tests;
#[cfg(test)]
mod verb_checks_tests;
#[cfg(test)]
mod verb_clean_tests;
#[cfg(test)]
mod verb_init_tests;
#[cfg(test)]
mod learn_report_tests;
#[cfg(test)]
mod verb_proven_tests;
#[cfg(test)]
mod verb_reproduce_tests;
#[cfg(test)]
mod verb_run_tests;
#[cfg(test)]
mod verb_show_tests;
#[cfg(test)]
mod verb_status_tests;
