//! tool_versions: the tools a check's run used and their versions, as its receipt records them (spec s7 `tools`).
use checks::Check;
use std::collections::BTreeMap;

/// Each tool `check`'s runner uses and its version, read from `version_output(tool)`, the text the tool prints for
/// `--version` (`None` when it could not be run). Only cargo's version can be read in this build: the runners crate
/// publishes no version reading for any other runner, so every other check records no tools.
pub(crate) fn tool_versions(check: &Check, version_output: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    match check.runner.as_deref() {
        Some("cargo") => version_output("cargo")
            .as_deref()
            .and_then(runners::cargo::parse_version)
            .map(|version| BTreeMap::from([("cargo".to_string(), version)]))
            .unwrap_or_default(),
        _ => BTreeMap::new(),
    }
}
