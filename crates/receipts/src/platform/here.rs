use std::collections::BTreeMap;

/// This machine's platform and its tool versions, as the caller gives them, for `--here` (spec s6, s12): only a
/// receipt made on this platform with these tool versions counts.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Here {
    /// The platform name, as `current_platform` gives it (for example `macos-arm64`).
    pub platform: String,
    /// Each tool's name and the version this machine has.
    pub tools: BTreeMap<String, String>,
}
