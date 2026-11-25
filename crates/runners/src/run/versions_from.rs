//! `versions_from`: which tools a check's run records, read from their version output.

use std::cell::RefCell;
use std::collections::BTreeMap;

use checks::Check;

use super::reader_for::reader_for;
use super::tool_form::tool_form;

/// The version recorded for a declared tool that could not be read. In parentheses so it is never a digit-led
/// version word, and so it reads as `name (unreadable)` in `ccjin show`.
const UNREADABLE: &str = "(unreadable)";

/// Tool name to version for `check`, from `version_output(tool)`, the tool's version output or None when it could
/// not be run; each tool is asked at most once. A check whose runner records versions gets that runner's `versions`
/// first (cargo asks for `cargo` and `rustc`, leaving out a tool whose output is None or does not parse unless the
/// check declares it). Then each of the check's declared `tools`, for every kind of check: one the runner recorded
/// keeps the runner's reading; one the runner asked and left out is `(unreadable)`; one with a `tool_form` row is
/// read by that row's parse; any other is read from the first word of its output's first non-empty line that starts
/// with a digit (less a trailing `,`, `;` or `)`), else that whole line. A declared tool that could not be run, ran
/// past the limit, failed, printed nothing or printed nothing its row's parse reads is recorded as `(unreadable)`,
/// never left out. The map is a BTreeMap, so it is in name order.
pub(crate) fn versions_from(
    check: &Check,
    version_output: &dyn Fn(&str) -> Option<String>,
) -> BTreeMap<String, String> {
    let asked = RefCell::new(BTreeMap::<String, Option<String>>::new());
    let ask = |tool: &str| {
        let known = asked.borrow().get(tool).cloned();
        known.unwrap_or_else(|| {
            let output = version_output(tool);
            asked.borrow_mut().insert(tool.to_owned(), output.clone());
            output
        })
    };
    let mut versions = reader_for(check)
        .ok()
        .and_then(|reader| reader.runner()?.versions)
        .map_or_else(BTreeMap::new, |versions| versions(&ask));
    for tool in &check.tools {
        versions.entry(tool.clone()).or_insert_with(|| {
            // A tool the runner asked and left out did not read; asking it again would give the same output.
            let output = if asked.borrow().contains_key(tool) { None } else { ask(tool) };
            let version = match tool_form(tool) {
                Some((_, parse)) => output.as_deref().and_then(parse),
                None => output.as_deref().and_then(version_in).map(str::to_owned),
            };
            version.unwrap_or_else(|| UNREADABLE.to_owned())
        });
    }
    versions
}

/// The version in `output`: the first word of its first non-empty line that starts with an ASCII digit, less a
/// trailing `,`, `;` or `)`, else that whole line trimmed. None when no line has anything on it.
fn version_in(output: &str) -> Option<&str> {
    let line = output.lines().map(str::trim).find(|line| !line.is_empty())?;
    let word = line.split_whitespace().find(|word| word.starts_with(|c: char| c.is_ascii_digit()));
    Some(word.map_or(line, |word| word.trim_end_matches([',', ';', ')'])))
}
