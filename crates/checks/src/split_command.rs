//! Splits a `run` string into words as a shell would, refusing what only a shell can do.

use std::iter::Peekable;
use std::str::CharIndices;

use crate::value_error::ValueError;

type Chars<'a> = Peekable<CharIndices<'a>>;

/// Characters that mean a shell feature (a variable, a wildcard, a pipe, a redirect, a list) when not quoted.
const SHELL_ONLY: &[char] = &['$', '`', '*', '?', '[', '|', '&', ';', '<', '>', '(', ')'];

/// The words of the command `s`, whose first character is at byte offset `at` in the file's text, so every error
/// points at the character it is about. Whitespace separates words; `'...'` is literal; `"..."` takes the escapes
/// `\"` `\\` `\$` `` \` ``; a `\x` outside quotes is a literal `x`; `""` is an empty word.
pub(crate) fn split_command(s: &str, at: usize) -> Result<Vec<String>, ValueError> {
    let mut chars = s.char_indices().peekable();
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    while let Some((i, c)) = chars.next() {
        if c.is_whitespace() {
            words.extend(word.take());
            continue;
        }
        let starts_word = word.is_none();
        let current = word.get_or_insert_with(String::new);
        match c {
            '\'' => single_quoted(&mut chars, current).ok_or_else(|| unclosed(at + i))?,
            '"' => double_quoted(&mut chars, current, at)?.ok_or_else(|| unclosed(at + i))?,
            // A backslash at the very end has nothing to escape and stays as written.
            '\\' => current.push(chars.next().map_or('\\', |(_, x)| x)),
            '~' | '#' if starts_word => return Err(needs_shell(c, at + i)),
            _ if SHELL_ONLY.contains(&c) => return Err(needs_shell(c, at + i)),
            _ => current.push(c),
        }
    }
    words.extend(word);
    if words.is_empty() {
        return Err(ValueError {
            at,
            what: "the command is empty".to_string(),
            fix: "name the program to run".to_string(),
        });
    }
    Ok(words)
}

/// Appends the text up to the closing `'`; `None` when the quote is never closed.
fn single_quoted(chars: &mut Chars<'_>, word: &mut String) -> Option<()> {
    for (_, c) in chars.by_ref() {
        if c == '\'' {
            return Some(());
        }
        word.push(c);
    }
    None
}

/// Appends the text up to the closing `"`, taking its escapes; `Ok(None)` when the quote is never closed.
/// A `\` before any other character stays, as a shell keeps it.
fn double_quoted(chars: &mut Chars<'_>, word: &mut String, at: usize) -> Result<Option<()>, ValueError> {
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok(Some(())),
            '$' | '`' => return Err(needs_shell(c, at + i)),
            '\\' => match chars.next() {
                Some((_, x)) if matches!(x, '"' | '\\' | '$' | '`') => word.push(x),
                Some((_, x)) => {
                    word.push('\\');
                    word.push(x);
                }
                None => return Ok(None),
            },
            _ => word.push(c),
        }
    }
    Ok(None)
}

fn needs_shell(c: char, at: usize) -> ValueError {
    ValueError {
        at,
        what: format!("the command uses `{c}`, which needs a shell"),
        fix: "use sh -c '...'".to_string(),
    }
}

fn unclosed(at: usize) -> ValueError {
    ValueError { at, what: "a quote is not closed".to_string(), fix: "close the quote".to_string() }
}

#[cfg(test)]
#[path = "split_command_tests.rs"]
mod split_command_tests;
