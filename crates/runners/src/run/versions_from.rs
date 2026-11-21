//! `versions_from`: which tools a check's run records, read from their `--version` output.

use std::collections::BTreeMap;

use checks::Check;

use super::reader::Reader;
use super::reader_for::reader_for;
use crate::cargo::{parse_rustc_version, parse_version};

/// Tool name to version for `check`, from `version_output(tool)`, the tool's `--version` output or None when it
/// could not be run. A cargo check asks for `cargo` and `rustc`; a tool whose output is None or does not parse is
/// left out. Any other check gives an empty map and asks for nothing.
pub(crate) fn versions_from(
    check: &Check,
    version_output: &dyn Fn(&str) -> Option<String>,
) -> BTreeMap<String, String> {
    if reader_for(check) != Ok(Reader::Cargo) {
        return BTreeMap::new();
    }
    let cargo = version_output("cargo").and_then(|output| parse_version(&output));
    let rustc = version_output("rustc").and_then(|output| parse_rustc_version(&output));
    [("cargo", cargo), ("rustc", rustc)]
        .into_iter()
        .filter_map(|(tool, version)| Some((tool.to_string(), version?)))
        .collect()
}
