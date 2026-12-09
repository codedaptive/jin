use std::collections::BTreeMap;

use super::{CheckPart, CodePart, Durations, FailingTest, LogPart, Outcome, Reach, TestsPart, TimePart};

/// One receipt (spec s7): what ran, against which code, with which tools, the verdict and where the evidence
/// is. Its JSON text goes through `ReceiptMirror` both ways (`serialize_receipt`, `deserialize_receipt`), which
/// holds the text's rules: the field names are its keys, a time that is not measured has no number, and
/// tests that are not counted have no counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Receipt {
    /// The first 16 hex of the SHA-256 of the text without `id` and `signature`; set by `seal_receipt`,
    /// `seal_full_receipt` or their `_built` forms.
    pub id: String,
    pub check: CheckPart,
    pub code: CodePart,
    /// `<os>-<arch>`, as `current_platform` gives it.
    pub platform: String,
    /// Each tool and its version.
    pub tools: BTreeMap<String, String>,
    /// The configured machine name, or a short hash of the host name.
    pub machine: String,
    pub outcome: Outcome,
    pub tests: TestsPart,
    /// The tests that failed and then passed on a rerun, each with the name, place and message from its first
    /// failing run; left out of the text when empty, so a receipt without it keeps its id. Never read to decide a
    /// verdict or an answer: the check is still proven.
    pub flaky: Vec<FailingTest>,
    /// `all` for a whole run, `reach` for a reach run, which then also carries `reach`, or `only` for an `--only` run,
    /// which then also carries `only` (spec s7 `selection` row).
    pub selection: String,
    /// A reach run's base, selected tests and base receipt; left out of the text when `None`, so a receipt without
    /// it keeps its id.
    pub reach: Option<Reach>,
    /// The test names an `--only` run's caller gave (spec s7 `selection` row, s13), scrubbed like every test name;
    /// left out of the text when `None`, so a receipt without it keeps its id. Such a receipt is partial: it is kept
    /// in the store only and never answers (`shared_scope` reads it as `Only`).
    pub only: Option<Vec<String>>,
    pub time: TimePart,
    /// The word for each of wall, CPU and build time (`receipt_times` answers them); left out of the text when `None`,
    /// so a receipt without it keeps its id. With it, a time that is not measured has no number in the text, and
    /// reading a text whose numbers disagree with its words is refused.
    pub durations: Option<Durations>,
    pub log: LogPart,
    /// The build that made the receipt (`seal_receipt_built`); left out of the text when `None`, so a receipt without
    /// it keeps its id.
    pub build: Option<String>,
    /// The build signature (`sign`) over the receipt's `id`, which hashes the rest of the text; left out of the text
    /// when `None`, and never part of the id.
    pub signature: Option<String>,
}
