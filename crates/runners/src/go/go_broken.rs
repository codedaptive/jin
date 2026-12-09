//! `go_broken`: the first line of a go run's transcript that says the run broke.
//!
//! No sibling unit tests: `go_verdict_tests.rs` proves the forms its rows show, and lines that are not found.

use super::after_position::after_position;
use super::broken_phrases::BROKEN_PHRASES;
use super::module_absent::module_absent;
use super::module_fetch_broken::module_fetch_broken;
use crate::broken::find_broken;

/// The first of a go run's transcript `lines`, in output order, that says the run broke, trimmed: one `find_broken`
/// finds with go's `BROKEN_PHRASES` or the check's `broken_when`; one whose module error holds a fetch
/// `module_fetch_broken` reads as broken (a 404 or 410 there is broken unless it is on a pinned version's module error
/// outside the checksum database); or one whose module error holds go's failed `git ls-remote` (direct mode), broken
/// whatever git or ssh printed. For the last, the line given is the first tab-led line right after it (git's stderr, a
/// tab before each line), or that line itself when the next line is not tab-led or the log ends. On a line
/// `module_absent` reads as the code's fault, go's phrases do not apply; `broken_when` and a module error at the line's
/// start still do.
pub(crate) fn go_broken(lines: impl IntoIterator<Item = String>, broken_when: &[String]) -> Option<String> {
    let mut git_wrapper: Option<String> = None;
    for line in lines {
        if let Some(wrapper) = git_wrapper.take() {
            return Some(if line.starts_with('\t') { line } else { wrapper }.trim().to_string());
        }
        let builtin: &[&str] = if module_absent(&line) { &[] } else { BROKEN_PHRASES };
        let lookup = wrapper_text(&line).map(|(text, pinned)| innermost(text, pinned));
        if find_broken([line.clone()], builtin, broken_when).is_some()
            || lookup.is_some_and(|(text, absent_is_code)| module_fetch_broken(text, absent_is_code))
        {
            return Some(line.trim().to_string());
        }
        if lookup.is_some_and(|(text, _)| {
            text.starts_with("git ls-remote ") || text.starts_with("invalid version: git ls-remote ")
        }) {
            git_wrapper = Some(line);
        }
    }
    git_wrapper.map(|wrapper| wrapper.trim().to_string())
}

/// The text after go's module error in `line`, and whether that error is the pinned form. go prints it after a
/// leading position `<file>.go:<line>:<col>: `; after a leading `go: ` and any space-free `<token>: ` or toolchain
/// `download go<version>: ` segments; or on a tab-led line of an import chain after one space-free `<token>: `. A
/// module error on a line that is neither tab-led nor after a position or `go: ` is never read: a test's own output
/// can start with a wrapper-shaped line, and go's never does.
fn wrapper_text(line: &str) -> Option<(&str, bool)> {
    if let Some(chained) = line.strip_prefix('\t') {
        return module_error(after_token(chained.trim())?);
    }
    let trimmed = line.trim();
    let Some(mut rest) = trimmed.strip_prefix("go: ") else {
        return module_error(after_position(trimmed)?);
    };
    loop {
        if let Some(after) = module_error(rest) {
            return Some(after);
        }
        rest = match rest.strip_prefix("download go") {
            Some(download) => after_token(download)?,
            None => after_token(rest)?,
        };
    }
}

/// The text after `text`'s leading go module error, `module <path>: ` or the pinned `<path>@<version>: `, the path
/// and version not empty and without spaces (a version may end `/go.mod`), and whether it is the pinned form.
fn module_error(text: &str) -> Option<(&str, bool)> {
    let (head, after) = text.split_once(": ")?;
    let word = |part: &str| !part.is_empty() && !part.contains(' ');
    match head.strip_prefix("module ") {
        Some(path) => word(path).then_some((after, false)),
        None => head.split_once('@').filter(|(path, version)| word(path) && word(version)).map(|_| (after, true)),
    }
}

/// The innermost lookup in `text`, the text after a module error whose form `pinned` tells, and whether a 404 or 410
/// in it is the code's: past a `verifying module: ` or `verifying go.mod: ` that wraps a second module error, the
/// text after that error, a checksum-database lookup, never the code's; otherwise `text`, the code's when `pinned`.
fn innermost(text: &str, pinned: bool) -> (&str, bool) {
    ["verifying module: ", "verifying go.mod: "]
        .iter()
        .find_map(|verifying| module_error(text.strip_prefix(verifying)?))
        .map_or((text, pinned), |(inner, _)| (inner, false))
}

/// The text after `text`'s leading `<token>: `, the token not empty and without spaces.
fn after_token(text: &str) -> Option<&str> {
    let (token, rest) = text.split_once(": ")?;
    (!token.is_empty() && !token.contains(' ')).then_some(rest)
}
