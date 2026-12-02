use super::{Answer, Dispute};

/// Where a check stands on one key, under its own rules and the caller's narrowing (`standing_for_key`).
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    /// The receipt that answers: `receipt` when it counts and its verdict is `proven` or `failed`; none when a
    /// platform's receipts disagree, unless a counted platform that does not dispute has a newest `failed`, which
    /// answers.
    pub answer: Option<Answer>,
    /// The receipt that stands for the key before the `fresh` rule, whatever its verdict.
    pub receipt: Option<Answer>,
    /// How long before the time asked that receipt started, in ms; 0 when it started later.
    pub age_ms: Option<u64>,
    /// Whether that receipt counts: there is one, and the check is not `fresh` or the caller's `--max-age` covers
    /// its age, and no platform's receipts disagree or that receipt is a newest `failed` of a counted platform that
    /// does not dispute.
    pub counts: bool,
    /// The named platforms, in the order named, whose newest attempt is absent or does not answer.
    pub missing_platforms: Vec<String>,
    /// The receipts of each platform whose counted receipts disagree (`dispute_among`, under the same narrowing), if
    /// one does; reported even when another platform's failure stands and counts.
    pub dispute: Option<Dispute>,
}
