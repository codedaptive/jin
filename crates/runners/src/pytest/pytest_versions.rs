use std::collections::BTreeMap;

use receipts::UNREADABLE_VERSION;

use super::parse_version::parse_version;

/// `pytest` to its version, from `ask("pytest")`, the version output of the pytest the run starts, or `None` when it
/// could not be run. A pytest that could not be run or whose output does not parse is recorded as `(unreadable)`,
/// never left out, so a receipt made while it could not be read never matches (spec s8). Python's own version is not
/// recorded: which interpreter a bare `pytest` runs under is not known without running Python, and `.python-version`
/// pins it.
pub(crate) fn pytest_versions(ask: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    let pytest = ask("pytest").and_then(|output| parse_version(&output));
    BTreeMap::from([("pytest".to_string(), pytest.unwrap_or_else(|| UNREADABLE_VERSION.to_owned()))])
}
