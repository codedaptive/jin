use std::collections::BTreeMap;

use receipts::UNREADABLE_VERSION;

use super::parse_swift_version::parse_swift_version;

/// `swift` to its version, from `ask("swift")`, the tool's `--version` output or `None` when it could not be run.
/// Output that is `None` or does not parse is recorded as `(unreadable)`, never left out, so a receipt made while it
/// could not be read never matches (spec s8).
pub(crate) fn swift_versions(ask: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    let swift = ask("swift").and_then(|output| parse_swift_version(&output));
    BTreeMap::from([("swift".to_string(), swift.unwrap_or_else(|| UNREADABLE_VERSION.to_owned()))])
}
