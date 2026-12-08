use std::collections::BTreeMap;

use receipts::UNREADABLE_VERSION;

/// `node` and `vitest` to their versions, from `ask(tool)`, the tool's version output or `None` when it could not
/// be run. node prints `v26.12.0`; vitest prints `vitest/4.1.12 darwin-arm64 node-v26.12.0`. A tool whose output is
/// `None` or does not parse is recorded as `(unreadable)`, never left out, so a receipt made while it could not be read
/// never matches (spec s8).
pub(crate) fn vitest_versions(ask: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    let node = ask("node").and_then(|output| {
        let word = output.split_whitespace().next()?;
        starts_with_digit(word.strip_prefix('v').unwrap_or(word))
    });
    let vitest = ask("vitest").and_then(|output| {
        let first_line = output.lines().next()?;
        first_line.split_whitespace().find_map(|word| starts_with_digit(word.strip_prefix("vitest/")?))
    });
    [("node", node), ("vitest", vitest)]
        .into_iter()
        .map(|(tool, version)| (tool.to_string(), version.unwrap_or_else(|| UNREADABLE_VERSION.to_owned())))
        .collect()
}

/// `word` as a version when it starts with a digit.
fn starts_with_digit(word: &str) -> Option<String> {
    word.starts_with(|c: char| c.is_ascii_digit()).then(|| word.to_string())
}
