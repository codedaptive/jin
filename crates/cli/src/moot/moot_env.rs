//! MootEnv: what MOOT-aware mode reads from the caller's environment (spec s16).
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.
use std::ffi::OsString;

/// The caller's environment as the mode needs it. The default is nothing set, so the mode cannot find `mootx01`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MootEnv {
    /// CCJIN_MOOT's value, when set and UTF-8.
    pub moot_var: Option<String>,
    /// The caller's PATH, where `mootx01` is looked for.
    pub path: Option<OsString>,
    /// Every value of the caller's environment, which the scrub takes out of a memory's text.
    pub env_values: Vec<String>,
}
