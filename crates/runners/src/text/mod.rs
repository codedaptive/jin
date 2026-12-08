//! Text handling shared by the runners' readers: a run's log read line by line, colour stripped, seconds summed.

mod colour_state;
mod colour_stripper;
mod colour_stripper_finish;
mod colour_stripper_push;
mod log_lines;
mod log_lines_next;
mod log_source;
mod plain_split;
mod plain_split_next_line;
mod run_log;
mod run_log_error;
mod run_log_file;
mod run_log_lines;
mod run_log_plain_lines;
mod run_log_text;
mod strip_colour;
mod summed_seconds;

#[cfg(test)]
mod run_log_error_tests;
#[cfg(test)]
mod run_log_lines_tests;
#[cfg(test)]
mod run_log_plain_lines_tests;
#[cfg(test)]
mod strip_colour_tests;
#[cfg(test)]
mod summed_seconds_tests;

pub use log_lines::LogLines;
pub(crate) use plain_split::PlainSplit;
pub use run_log::RunLog;
pub use strip_colour::strip_colour;
pub(crate) use summed_seconds::summed_seconds;
