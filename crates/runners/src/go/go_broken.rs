//! `go_broken`: the first line of a go run's transcript that says the run broke.
//!
//! No sibling unit tests: `go_verdict_tests.rs` proves the forms its rows show, and lines that are not found.

use super::after_position::after_position;
use super::broken_phrases::BROKEN_PHRASES;
use super::module_absent::module_absent;
use super::module_fetch_broken::module_fetch_broken;
use crate::broken::find_broken;

/// The first of a go run's transcript `lines`, in output order, that says the run broke, trimmed: one `find_broken`
/// finds with go's `BROKEN_PHRASES` or the check's `broken_when`; one whose module error (where `wrapper_text` reads
/// one, given the line before) holds a fetch `module_fetch_broken` reads as broken (a 404 or 410 there is broken
/// unless `wrapper_text` marks it the code's and `innermost` finds it outside the checksum database); or one whose
/// module error holds go's failed `git ls-remote` (direct mode), broken whatever git or ssh printed. For the last, the
/// line given is the first tab-led line right after it (git's stderr, a tab before each line), or that line itself
/// when the next line is not tab-led or the log ends. On a line `module_absent` reads as the code's fault, go's
/// phrases do not apply; `broken_when` and a fetch failure `module_fetch_broken` reads after a module error still do.
pub(crate) fn go_broken(lines: impl IntoIterator<Item = String>, broken_when: &[String]) -> Option<String> {
    let mut git_wrapper: Option<String> = None;
    let mut previous = String::new();
    for line in lines {
        if let Some(wrapper) = git_wrapper.take() {
            return Some(if line.starts_with('\t') { line } else { wrapper }.trim().to_string());
        }
        let builtin: &[&str] = if module_absent(&line) { &[] } else { BROKEN_PHRASES };
        let lookup = wrapper_text(&line, &previous).map(|(text, pinned)| innermost(text, pinned));
        if find_broken([line.clone()], builtin, broken_when).is_some()
            || lookup.is_some_and(|(text, absent_is_code)| module_fetch_broken(text, absent_is_code))
        {
            return Some(line.trim().to_string());
        }
        if lookup.is_some_and(|(text, _)| {
            text.starts_with("git ls-remote ") || text.starts_with("invalid version: git ls-remote ")
        }) {
            git_wrapper = Some(line);
        } else {
            previous = line;
        }
    }
    git_wrapper.map(|wrapper| wrapper.trim().to_string())
}

/// The text after go's module error in `line`, and whether a 404 or 410 after it is the code's, where go prints one:
/// after a leading position `<file>.go:<line>:<col>: ` (`go_module_error`); after a leading `go: ` (`go_text`); on a
/// tab-led line (`chain_text`); and on the line under go test's header (`is_header`). A module error anywhere else,
/// such as at the start of a test's own output line, is never read.
fn wrapper_text<'a>(line: &'a str, previous: &str) -> Option<(&'a str, bool)> {
    if let Some(chained) = line.strip_prefix('\t') {
        return chain_text(chained.trim(), previous);
    }
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("go: ") {
        return go_text(rest);
    }
    match after_position(trimmed) {
        Some(after) => go_module_error(after),
        None if is_header(previous) => pattern_error(trimmed).or_else(|| go_module_error(trimmed)),
        None => None,
    }
}

/// The module error in `rest`, the text after a leading `go: `: at its start, or after `pattern <pattern>: `
/// (`pattern_error`), or past any space-free `<token>: ` or toolchain `download go<version>: ` segments before it.
fn go_text(mut rest: &str) -> Option<(&str, bool)> {
    loop {
        if let Some(after) = go_module_error(rest).or_else(|| pattern_error(rest)) {
            return Some(after);
        }
        rest = match rest.strip_prefix("download go") {
            Some(download) => after_token(download)?,
            None => after_token(rest)?,
        };
    }
}

/// The module error on a tab-led line, `chained` its text: at its start, when pinned and the line before is a level
/// of a requirement chain (`requires_line`); or after one space-free `<token>: `, the package path that starts a line
/// of an import chain.
fn chain_text<'a>(chained: &'a str, previous: &str) -> Option<(&'a str, bool)> {
    let requirement = requires_line(previous);
    requirement.then(|| pinned_error(chained)).flatten().or_else(|| go_module_error(after_token(chained)?))
}

/// Whether `line`, trimmed and with an optional leading `go: ` removed, is `<path>@<version> requires`, the path and
/// version not empty and without spaces: the level go prints above a tab-led line of a requirement chain (not an
/// upgrade's `updating to` level).
fn requires_line(line: &str) -> bool {
    let trimmed = line.trim();
    let module = trimmed.strip_prefix("go: ").unwrap_or(trimmed).strip_suffix(" requires");
    module.and_then(|module| module.split_once('@')).is_some_and(|(path, version)| word(path) && word(version))
}

/// Whether `line` is go test's header: `# ` and one non-empty space-free token, the import path or pattern.
fn is_header(line: &str) -> bool {
    line.trim_end().strip_prefix("# ").is_some_and(word)
}

/// The text after `text`'s leading go module error, and whether a 404 or 410 after it is the code's: true for the
/// pinned form, and for any module error after go's `cannot find module providing package <pkg>: ` (the package one
/// space-free token), which go prints when no module provides an imported package.
fn go_module_error(text: &str) -> Option<(&str, bool)> {
    match text.strip_prefix("cannot find module providing package ") {
        Some(package) => module_error(after_token(package)?).map(|(after, _)| (after, true)),
        None => module_error(text),
    }
}

/// The text after the module error that follows `text`'s leading `pattern <pattern>: ` (the pattern one space-free
/// token), and whether a 404 or 410 after it is the code's: the module error's own, true only when pinned.
fn pattern_error(text: &str) -> Option<(&str, bool)> {
    module_error(after_token(text.strip_prefix("pattern ")?)?)
}

/// The text after `text`'s leading pinned module error `<path>@<version>: ` (`module_error`), with true.
fn pinned_error(text: &str) -> Option<(&str, bool)> {
    module_error(text).filter(|(_, pinned)| *pinned)
}

/// The text after `text`'s leading go module error, `module <path>: ` or the pinned `<path>@<version>: `, the path
/// and version not empty and without spaces (a version may end `/go.mod`), and whether it is the pinned form.
fn module_error(text: &str) -> Option<(&str, bool)> {
    let (head, after) = text.split_once(": ")?;
    match head.strip_prefix("module ") {
        Some(path) => word(path).then_some((after, false)),
        None => head.split_once('@').filter(|(path, version)| word(path) && word(version)).map(|_| (after, true)),
    }
}

/// The innermost lookup in `text`, the text after a module error, and whether a 404 or 410 in it is the code's: past a
/// `verifying module: ` or `verifying go.mod: ` that wraps a second module error, the text after that error, a
/// checksum-database lookup, never the code's; otherwise `text`, the code's when `pinned` (`wrapper_text`).
fn innermost(text: &str, pinned: bool) -> (&str, bool) {
    ["verifying module: ", "verifying go.mod: "]
        .iter()
        .find_map(|verifying| module_error(text.strip_prefix(verifying)?))
        .map_or((text, pinned), |(inner, _)| (inner, false))
}

/// The text after `text`'s leading `<token>: `, the token a `word`.
fn after_token(text: &str) -> Option<&str> {
    let (token, rest) = text.split_once(": ")?;
    word(token).then_some(rest)
}

/// Whether `part` is not empty and holds no space: a path, version or token as go prints it.
fn word(part: &str) -> bool {
    !part.is_empty() && !part.contains(' ')
}
