use std::collections::BTreeMap;

use super::parse_version::parse_version;

/// `pytest` to its version, from `ask("pytest")`, the version output of the pytest the run starts, or `None` when it
/// could not be run; empty when that is `None` or does not parse. Python's own version is not recorded: which
/// interpreter a bare `pytest` runs under is not known without running Python, and `.python-version` pins it.
pub(crate) fn pytest_versions(ask: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    ask("pytest")
        .and_then(|output| parse_version(&output))
        .map(|version| ("pytest".to_string(), version))
        .into_iter()
        .collect()
}
