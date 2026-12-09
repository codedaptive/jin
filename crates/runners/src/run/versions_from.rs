//! `versions_from`: which tools a check's run records, read from their version output.

use std::collections::BTreeMap;

use checks::Check;
use receipts::UNREADABLE_VERSION;

use super::reader_for::reader_for;
use super::tool_form::tool_form;

/// Tool name to version for `check`, from `version_output(tool)`, the tool's version output or None when it could not
/// be run; each tool is asked at most once. A check whose runner records versions gets that runner's `versions` first,
/// each tool the runner asks recorded as the runner reads it, `(unreadable)` where its output is None or does not
/// parse (cargo records `cargo` and `rustc`). Then each of the check's declared `tools`, for every kind of check: one
/// the runner recorded keeps the runner's reading, unasked again; one with a `tool_form` row is read by that row's
/// parse; any other is read from the first word of its output's first non-empty line that starts with a digit (less a
/// trailing `,`, `;` or `)`), else that whole line. A declared tool that could not be run, ran past the limit, failed,
/// printed nothing or printed nothing its row's parse reads is recorded as `(unreadable)`, never left out. The map is
/// a BTreeMap, so it is in name order.
pub(crate) fn versions_from(
    check: &Check,
    version_output: &dyn Fn(&str) -> Option<String>,
) -> BTreeMap<String, String> {
    let mut versions = reader_for(check)
        .ok()
        .and_then(|reader| reader.runner()?.versions)
        .map_or_else(BTreeMap::new, |versions| versions(version_output));
    for tool in &check.tools {
        versions.entry(tool.clone()).or_insert_with(|| {
            let output = version_output(tool);
            let version = match tool_form(tool) {
                Some((_, parse)) => output.as_deref().and_then(parse),
                None => output.as_deref().and_then(version_in).map(str::to_owned),
            };
            version.unwrap_or_else(|| UNREADABLE_VERSION.to_owned())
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
