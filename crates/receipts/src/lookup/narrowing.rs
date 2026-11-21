use crate::platform::Here;

/// What the caller narrows the answer by (spec s6, s12), and when it asks.
#[derive(Clone, Debug, PartialEq)]
pub struct Narrowing {
    /// `--here`: only receipts made on this platform with these tool versions count.
    pub here: Option<Here>,
    /// `--max-age`: a `fresh` check's receipt counts when it is no older than this, in ms.
    pub max_age_ms: Option<u64>,
    /// The time the question is asked, in ms since the epoch; a receipt's age is measured to it.
    pub now_ms: u64,
}
