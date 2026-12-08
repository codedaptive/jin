use super::{Number, Receipt, ReproducesPart};

/// The receipt with the parts added after milestone 1, kept beside `Receipt`, which they leave unchanged. In its
/// JSON text the receipt's keys sit at the top level beside the added ones, and `skipped_names` and `not_counted`
/// inside `tests` (`serialize_full_receipt`, `deserialize_full_receipt`). With no numbers, no reproduces, no
/// replaces, no settles, no skipped names and `not_counted` false its text is exactly the `Receipt`'s, so receipts
/// written before keep their ids. Later parts are added here the same way: optional, and left out of the text
/// when empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FullReceipt {
    pub receipt: Receipt,
    pub numbers: Vec<Number>,
    pub reproduces: Option<ReproducesPart>,
    /// The ids of the receipts of the check under the same key and platform this whole run found in the directory
    /// and now stands in place of (spec s7); they stay in the directory.
    pub replaces: Vec<String>,
    /// For a run that settled a dispute, the ids of the receipts that disagreed, each also in `replaces` (spec s7,
    /// s9); empty for any other run.
    pub settles: Vec<String>,
    /// The names of the tests this run skipped (spec s7), scrubbed like every test name (`scrub_full_receipt`).
    pub skipped_tests: Vec<String>,
    /// True when the runner found no test results, so the receipt says its tests were not counted (spec s7, s10):
    /// its text then has no `passed`, `failed` or `skipped`, and the `TestsPart` reads back zeros there that no
    /// answer may show as a count.
    pub not_counted: bool,
}
