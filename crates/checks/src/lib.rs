//! checks: reads the check file a repository declares.

mod as_bool;
mod as_env;
mod as_limit;
mod as_paths;
mod as_string;
mod as_strings;
mod check;
mod check_file;
mod checked;
mod cover;
mod definition;
mod is_never_covered;
mod kind;
mod kind_word;
mod line_col;
mod problem;
mod problem_display;
mod read_check;
mod read_checks;
mod read_cover;
mod read_field;
mod read_file;
mod read_id;
mod read_kind;
mod read_run;
mod read_starts;
mod resolve_path;
mod runner_from_run;
mod split_command;
mod to_problem;
mod unknown_keys;
mod value_error;

#[cfg(test)]
mod as_bool_tests;
#[cfg(test)]
mod as_env_tests;
#[cfg(test)]
mod as_limit_tests;
#[cfg(test)]
mod as_paths_tests;
#[cfg(test)]
mod as_string_tests;
#[cfg(test)]
mod as_strings_tests;
#[cfg(test)]
mod definition_tests;
#[cfg(test)]
mod is_never_covered_tests;
#[cfg(test)]
mod kind_word_tests;
#[cfg(test)]
mod line_col_tests;
#[cfg(test)]
mod problem_display_tests;
#[cfg(test)]
mod read_check_tests;
#[cfg(test)]
mod read_checks_tests;
#[cfg(test)]
mod read_cover_tests;
#[cfg(test)]
mod read_field_tests;
#[cfg(test)]
mod read_file_tests;
#[cfg(test)]
mod read_id_tests;
#[cfg(test)]
mod read_kind_tests;
#[cfg(test)]
mod read_run_tests;
#[cfg(test)]
mod read_starts_tests;
#[cfg(test)]
mod resolve_path_tests;
#[cfg(test)]
mod runner_from_run_tests;
#[cfg(test)]
mod split_command_tests;
#[cfg(test)]
mod to_problem_tests;
#[cfg(test)]
mod unknown_keys_tests;

pub use check::Check;
pub use check_file::CheckFile;
pub use checked::Checked;
pub use cover::Cover;
pub use definition::definition;
pub use is_never_covered::is_never_covered;
pub use kind::Kind;
pub use kind_word::kind_word;
pub use problem::Problem;
pub use read_checks::read_checks;
pub use runner_from_run::runner_from_run;
