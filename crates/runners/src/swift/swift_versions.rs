use std::collections::BTreeMap;

use super::parse_swift_version::parse_swift_version;

/// `swift` to its version, from `ask("swift")`, the tool's `--version` output or `None` when it could not be run.
/// Empty when the output is `None` or does not parse.
pub(crate) fn swift_versions(ask: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    ask("swift")
        .and_then(|output| parse_swift_version(&output))
        .map(|version| ("swift".to_string(), version))
        .into_iter()
        .collect()
}
