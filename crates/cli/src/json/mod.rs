//! json: a small JSON value and its compact text, for `--json` and the savings log.
mod json_count;
mod json_text;
mod json_value;

pub use json_count::json_count;
pub use json_text::json_text;
pub use json_value::JsonValue;

#[cfg(test)]
mod json_count_tests;
#[cfg(test)]
mod json_text_tests;
