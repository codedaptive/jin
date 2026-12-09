//! Reads a check's `run`: a list of words, or a string split as a shell would.

use std::ops::Range;

use toml::de::DeValue;
use toml::Spanned;

use crate::as_strings::as_strings;
use crate::split_command::split_command;
use crate::value_error::ValueError;

/// The command's words. A list is taken as written, but must name a program; a string is split by
/// `split_command`. `text` is the file's whole text, used to place errors inside the string.
pub(crate) fn read_run(value: &Spanned<DeValue<'_>>, text: &str) -> Result<Vec<String>, ValueError> {
    match value.get_ref() {
        DeValue::String(s) => match content_start(value.span(), s, text) {
            Some(at) => split_command(s, at),
            None => {
                let start = value.span().start;
                split_command(s, start).map_err(|e| ValueError { at: start, ..e })
            }
        },
        DeValue::Array(items) => {
            let words = as_strings(value, "run")?;
            match words.first() {
                Some(program) if !program.is_empty() => Ok(words),
                _ => Err(ValueError {
                    at: items.first().unwrap_or(value).span().start,
                    what: "the command is empty".to_string(),
                    fix: "name the program to run".to_string(),
                }),
            }
        }
        _ => Err(ValueError {
            at: value.span().start,
            what: "`run` is not a string or a list of strings".to_string(),
            fix: "write run = \"program args\" or run = [\"program\", \"args\"]".to_string(),
        }),
    }
}

/// The byte offset of the string's first character in the file: just past the opening quote when the raw text is
/// the decoded string in one pair of quotes. `None` when escapes or a multi-line form make the raw text differ:
/// offsets inside the string then no longer match the file, so the caller points errors at the value's start.
fn content_start(span: Range<usize>, decoded: &str, text: &str) -> Option<usize> {
    let inner = text.get(span.start + 1..span.end.saturating_sub(1));
    let quoted = text.get(span.start..span.start + 1).is_some_and(|q| q == "\"" || q == "'");
    (quoted && inner == Some(decoded)).then_some(span.start + 1)
}

#[cfg(test)]
#[path = "read_run_tests.rs"]
mod read_run_tests;
