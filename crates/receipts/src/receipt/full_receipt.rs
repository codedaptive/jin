use super::{Number, Receipt, ReproducesPart};

/// The receipt with the parts added after milestone 1, kept beside `Receipt` so callers that build a `Receipt`
/// keep compiling. In its JSON text the receipt's keys sit at the top level beside the added ones, and the
/// skipped names inside `tests` as `skipped_names` (`serialize_full_receipt`, `deserialize_full_receipt`). With no
/// numbers, no reproduces, no replaces and no skipped names its text is exactly the `Receipt`'s, so receipts
/// written before keep their ids. Later parts are added here the same way: optional, and left out of the text
/// when empty.
#[derive(Clone, Debug, PartialEq)]
pub struct FullReceipt {
    pub receipt: Receipt,
    pub numbers: Vec<Number>,
    pub reproduces: Option<ReproducesPart>,
    /// The ids of the receipts this run replaced when it settled a dispute (spec s7, s9); empty for any other run.
    pub replaces: Vec<String>,
    /// The names of the tests this run skipped (spec s7), scrubbed like every test name (`scrub_full_receipt`).
    pub skipped_tests: Vec<String>,
}
