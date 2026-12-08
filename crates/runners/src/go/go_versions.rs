use std::collections::BTreeMap;

use receipts::UNREADABLE_VERSION;

use super::parse_go_version::parse_go_version;

/// `go` to its version, from `ask("go")`, its `go version` output or `None` when it could not be run. Output that is
/// `None` or does not parse is recorded as `(unreadable)`, never left out, so a receipt made while it could not be
/// read never matches (spec s8).
pub(crate) fn go_versions(ask: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    let go = ask("go").and_then(|output| parse_go_version(&output));
    BTreeMap::from([("go".to_string(), go.unwrap_or_else(|| UNREADABLE_VERSION.to_owned()))])
}
