use crate::platform::Here;

/// What the caller narrows the answer by (spec s6, s12), and when it asks. The default's `now_ms` 0 is not a
/// time: a caller that sets `max_age_ms` must set `now_ms` too, or every receipt's age comes out 0 and counts as
/// fresh (`standing_for_key`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Narrowing {
    /// `--here`: only receipts made on this platform with these tool versions count.
    pub here: Option<Here>,
    /// `--max-age`: a `fresh` check's receipt counts when it is no older than this, in ms.
    pub max_age_ms: Option<u64>,
    /// The time the question is asked, in ms since the epoch; a receipt's age is measured to it.
    pub now_ms: u64,
    /// `--reach-ok`: a reach receipt counts together with the base receipt it carries (spec s13); false = only
    /// whole runs count.
    pub reach_ok: bool,
    /// Only receipts made by this build and validly signed by it may answer (a caller asking for one build's answer
    /// passes that build; a reach receipt's carried base may be signed by any build); the newest attempt stands on its
    /// platform, so a newer receipt of another build on that platform leaves no answer there; `None`: any build counts.
    pub build: Option<String>,
    /// Only receipts with a valid build signature (`signature_valid`) may answer; the newest attempt stands on its
    /// platform, so a newer unsigned one on that platform leaves no answer there.
    pub require_signature: bool,
}
