//! RunsCheck: one check of a `ccjin run` call, as its runs.jsonl line records it.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// One check of a `ccjin run` call as its runs.jsonl line records it (spec s16): run, answered, or neither.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunsCheck {
    /// The check's id.
    pub check: String,
    /// The id of the receipt that answered or was written; None when the check wrote none.
    pub receipt: Option<String>,
    /// True when a receipt answered the check and nothing ran.
    pub answered: bool,
    /// The verdict's word (`verdict_word`).
    pub verdict: String,
    /// When the receipted run started, in milliseconds since the epoch; None when the call has no count for it.
    pub started_ms: Option<u64>,
    /// The receipted run's wall seconds; None when not measured or the call has no count for it.
    pub wall_seconds: Option<f64>,
}
