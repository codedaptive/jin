//! MootEvent: one thing a call met that MOOT-aware mode files (spec s16).
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// One event of a `run`, `learn` or `reproduce` call: the check it is about, that check's level, and what happened,
/// one line of text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MootEvent {
    /// The check's id.
    pub check: String,
    /// The check's level, when it has one.
    pub level: Option<String>,
    /// What happened, as `flaky: ...`, `broken: ...`, `run again: ...` and the like.
    pub what: String,
}
