use std::collections::BTreeMap;

use super::parse_go_version::parse_go_version;

/// `go` to its version, from `ask("go")`, its `go version` output or `None` when it could not be run. Left out
/// when the output is `None` or does not parse.
pub(crate) fn go_versions(ask: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    ask("go").and_then(|output| parse_go_version(&output)).map(|version| ("go".to_string(), version)).into_iter().collect()
}
