//! `go_broken`: the first line of a go run's transcript that says the run broke.
//!
//! No sibling unit tests: `go_verdict_tests.rs` proves the forms its rows show, and lines that are not found.

use super::broken_phrases::BROKEN_PHRASES;
use super::module_absent::module_absent;
use super::module_fetch_broken::module_fetch_broken;
use crate::broken::find_broken;

/// What git prints when it could not reach a module's repository.
const GIT_UNREACHED: &[&str] = &["could not resolve host", "unable to access", "timed out"];

/// The first of a go run's transcript `lines`, in output order, trimmed, that says the run broke:
/// one `find_broken` finds with go's `BROKEN_PHRASES` or the check's `broken_when`; one whose `module <path>: `
/// wrapper holds a fetch `module_fetch_broken` reads as broken; or a tab-led line of git's stderr saying git could
/// not reach the repository, inside the run of tab-led lines go prints after a wrapper whose text starts
/// `git ls-remote` (go's RunError: the command, `exit status 128:`, then git's stderr a tab before each line). On
/// a line `module_absent` reads as the code's fault, go's phrases do not apply; `broken_when`, the fetch and the
/// git rules still do.
pub(crate) fn go_broken(lines: impl IntoIterator<Item = String>, broken_when: &[String]) -> Option<String> {
    let mut in_git_block = false;
    lines.into_iter().find_map(|line| {
        let builtin: &[&str] = if module_absent(&line) { &[] } else { BROKEN_PHRASES };
        let tab_led = line.starts_with('\t');
        let found = find_broken([line.clone()], builtin, broken_when).is_some()
            || wrapper_text(&line).is_some_and(module_fetch_broken)
            || (tab_led && in_git_block && GIT_UNREACHED.iter().any(|phrase| line.to_lowercase().contains(phrase)));
        if !tab_led {
            in_git_block = wrapper_text(&line).is_some_and(|text| text.starts_with("git ls-remote"));
        }
        found.then(|| line.trim().to_string())
    })
}

/// The text after go's `module <path>: ` wrapper in `line`, its path not empty and without spaces. go prints the
/// wrapper after a leading position `<file>.go:<line>:<col>: `, after a leading `go: ` and any space-free
/// `<token>: ` segments, or on a tab-led line of an import chain after one space-free `<token>: `. Never at
/// column 0: a test's own output can start with a wrapper-shaped line, and go's never does.
fn wrapper_text(line: &str) -> Option<&str> {
    let rest = match line.strip_prefix('\t') {
        Some(chained) => after_token(chained.trim())?,
        None => {
            let trimmed = line.trim();
            match trimmed.strip_prefix("go: ") {
                Some(mut rest) => {
                    while !rest.starts_with("module ") {
                        rest = after_token(rest)?;
                    }
                    rest
                }
                None => after_position(trimmed)?,
            }
        }
    };
    let (path, after) = rest.strip_prefix("module ")?.split_once(": ")?;
    (!path.is_empty() && !path.contains(' ')).then_some(after)
}

/// The text after `text`'s leading `<token>: `, the token not empty and without spaces.
fn after_token(text: &str) -> Option<&str> {
    let (token, rest) = text.split_once(": ")?;
    (!token.is_empty() && !token.contains(' ')).then_some(rest)
}

/// The text after `line`'s leading go position `<file>.go:<line>:<col>: `, the file a non-space run ending in `.go`.
fn after_position(line: &str) -> Option<&str> {
    let (position, rest) = line.split_once(": ")?;
    let mut parts = position.rsplitn(3, ':');
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let (col, row, file) = (parts.next()?, parts.next()?, parts.next()?);
    (digits(col) && digits(row) && file.ends_with(".go") && !file.contains(' ')).then_some(rest)
}
