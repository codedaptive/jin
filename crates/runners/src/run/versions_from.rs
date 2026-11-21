//! `versions_from`: which tools a check's run records, read from their `--version` output.

use std::collections::BTreeMap;

use checks::Check;

use super::reader_for::reader_for;

/// Tool name to version for `check`, from `version_output(tool)`, the tool's version output or None when it could
/// not be run. A check whose runner records versions asks that runner's `versions` (cargo asks for `cargo` and
/// `rustc`, leaving out a tool whose output is None or does not parse). Any other check gives an empty map and asks
/// for nothing.
pub(crate) fn versions_from(
    check: &Check,
    version_output: &dyn Fn(&str) -> Option<String>,
) -> BTreeMap<String, String> {
    reader_for(check)
        .ok()
        .and_then(|reader| reader.runner()?.versions)
        .map_or_else(BTreeMap::new, |versions| versions(version_output))
}
