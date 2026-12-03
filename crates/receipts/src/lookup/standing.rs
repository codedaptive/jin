use super::{Answer, Dispute};

/// Where a check stands on one key, under its own rules and the caller's narrowing (`standing_for_key`). Under
/// `narrowing.here`, `answer`, `receipt`, `age_ms` and `counts` are this machine's platform's alone, and `others`
/// holds each other named platform's newest attempt; `whole_check_receipt` gives the receipt the whole check stands on.
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    /// The receipt that answers: `receipt` when its verdict is `proven`, `failed` or `flaky` and, but for a `flaky`
    /// verdict, it counts (a `flaky` receipt answers even where flaky does not count for the check). Without `here`,
    /// none when a platform's receipts disagree, unless a counted platform that does not dispute has a newest
    /// `failed`, which answers. Under `here`, this platform's receipt alone.
    pub answer: Option<Answer>,
    /// The receipt that stands for the key before the `fresh` rule, whatever its verdict; under `here`, this
    /// platform's newest attempt.
    pub receipt: Option<Answer>,
    /// How long before the time asked that receipt started, in ms; 0 when it started later.
    pub age_ms: Option<u64>,
    /// Whether that receipt counts: there is one, and the check is not `fresh` or the caller's `--max-age` covers
    /// its age, and, without `here`, no platform's receipts disagree or that receipt is a newest `failed` of a
    /// counted platform that does not dispute; under `here`, no dispute holds a receipt of this platform. False for a
    /// `flaky` receipt unless flaky counts for the check (`flaky_counts`), while `answer` still holds it.
    pub counts: bool,
    /// The named platforms, in the order named, whose newest attempt is absent or does not answer.
    pub missing_platforms: Vec<String>,
    /// Under `here`, the newest attempt of each other platform the check names, in the order named and each once, as
    /// judged (after shadowing), whatever its verdict; a platform with none is left out. Empty without `here` or
    /// without named platforms.
    pub others: Vec<Answer>,
    /// The receipts of each platform whose counted receipts disagree (`dispute_among`, under the same narrowing), if
    /// one does; reported even when it leaves the receipt that stands counted (another platform's failure stands, or
    /// under `here` the dispute is on another platform).
    pub dispute: Option<Dispute>,
}
