use std::collections::BTreeMap;

/// This machine's platform and its tool versions, as the caller gives them in `Narrowing.here` (spec s8, s12). Under
/// it a receipt from this platform answers only when made with these tool versions (`mismatch_of`); the lookups judge
/// a receipt from another platform the check names as recorded, since its tools cannot be read here, while write-back
/// refuses any receipt from another platform.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Here {
    /// The platform name, as `current_platform` gives it (for example `macos-arm64`).
    pub platform: String,
    /// Each tool's name and the version this machine has.
    pub tools: BTreeMap<String, String>,
}
