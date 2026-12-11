//! Shown: what `ccjin show` answers about one receipt.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// One receipt found by its id or for a check, where it was found, and its log or its test names when asked for.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shown {
    pub receipt: receipts::Receipt,
    /// The folder the receipt's file is in under validation/jin/, shared with everyone who has the repository,
    /// as repo-relative '/'-separated text from receipts (its check's folder, or the legacy folder named by the raw
    /// check id); `None` when it is in this machine's store alone.
    pub folder: Option<String>,
    /// The whole log this machine kept for the receipt: `Some` only when it was asked for and is kept here, since
    /// logs stay on the machine that ran the check.
    pub log: Option<Vec<u8>>,
    /// The names of the receipt's tests, one per test the tool reports: `Some` only when they were asked for and
    /// are here, in the receipt's test list in validation/jin/ or in the run's results in this machine's store.
    pub tests: Option<Vec<String>>,
    /// The shown receipt's named numbers in its order (a measure's, spec s7), read from its receipt file; empty for
    /// any other receipt or when the file does not read back.
    pub numbers: Vec<receipts::Number>,
    /// The receipt was found for a check on its code here, not by its id.
    pub for_check: bool,
    /// Found for a check answered from its receipts, and the receipts that count for that code disagree, so the
    /// receipt shown answers nothing. A fresh check's dispute is in `dispute` instead.
    pub disputed: bool,
    /// Found for a check, the named platforms with no proof of their own, in the order named; empty otherwise.
    pub owed: Vec<String>,
    /// Found for a fresh check: how long before the question its newest receipt on this code started, in ms. That
    /// receipt is a record, not an answer. `None` otherwise.
    pub fresh_age_ms: Option<u64>,
    /// Found for a fresh check whose receipts in validation/jin/ that count on this code disagree: those
    /// receipts, oldest first (spec s9: a disagreement is a verdict). `None` otherwise.
    pub dispute: Option<receipts::Dispute>,
    /// The tests `dispute` is about, each one a failed receipt of it failed and a proven receipt on the same platform
    /// passed; empty without one.
    pub disputed_tests: Vec<String>,
    /// Found for a check, each other platform the check names with its newest
    /// receipt, as judged, in the order named (`Standing.others`); empty otherwise.
    pub others: Vec<receipts::Answer>,
    /// A `flaky` verdict counts as proven for the check (`receipts::flaky_counts`); false when found by id, so a
    /// flaky receipt named by its id gives its own code, 7.
    pub flaky_counts: bool,
    /// Found for a check that no receipt answers on this machine: the receipt is the newest standing elsewhere
    /// (`receipts::unmatched_for_key`), named with what differs, which this is; its verdict still sets the exit code.
    /// `None` otherwise.
    pub unmatched: Option<receipts::Mismatch>,
    /// Found for a check on this machine's platform and tools: the receipt is this machine's newest on the check's
    /// code and its verdict answers nothing (`no tests`, `hung`, `broken`; spec s8; a `not available` one never counts
    /// for the key), named with its verdict and reason; its verdict still sets the exit code. False otherwise.
    pub not_answering: bool,
    /// Found by its id, the command words of the receipt's ad hoc check (`ccjin run -- <command>`), which name it in a
    /// step that runs it again: as `adhoc_words` gives them, for a receipt with no check file, or a `--failed` one
    /// whose definition is the ad hoc check's own. Empty for any other receipt, and when found for a check, which
    /// is always a declared one.
    pub adhoc: Vec<String>,
}
