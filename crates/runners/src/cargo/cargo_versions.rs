//! `cargo_versions`: the tool versions a cargo check's receipt records.
//!
//! No sibling unit tests: it is proved by `run/versions_from_tests.rs`, which reads it through the registry.

use std::collections::BTreeMap;

use receipts::UNREADABLE_VERSION;

use super::parse_rustc_version::parse_rustc_version;
use super::parse_version::parse_version;

/// `cargo` and `rustc` to their versions, from `ask(tool)`, the tool's `--version` output or `None` when it could
/// not be run. A tool whose output is `None` or does not parse is recorded as `(unreadable)`, never left out, so a
/// receipt made while it could not be read never matches (spec s8).
pub(crate) fn cargo_versions(ask: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    let cargo = ask("cargo").and_then(|output| parse_version(&output));
    let rustc = ask("rustc").and_then(|output| parse_rustc_version(&output));
    [("cargo", cargo), ("rustc", rustc)]
        .into_iter()
        .map(|(tool, version)| (tool.to_string(), version.unwrap_or_else(|| UNREADABLE_VERSION.to_owned())))
        .collect()
}
