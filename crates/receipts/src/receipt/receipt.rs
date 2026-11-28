use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{CheckPart, CodePart, FailingTest, LogPart, Outcome, Reach, TestsPart, TimePart};

/// One receipt (spec s7): what ran, against which code, with which tools, the verdict and where the evidence
/// is. The field names are its JSON keys.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flaky: Vec<FailingTest>,
    /// `all` for a whole run, `reach` for a reach run, which then also carries `reach`.
    pub selection: String,
    /// A reach run's base, selected tests and base receipt; left out of the text when `None`, so a receipt without
    /// it keeps its id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reach: Option<Reach>,
    pub time: TimePart,
    pub log: LogPart,
    /// The build that made the receipt (`seal_receipt_built`); left out of the text when `None`, so a receipt without
    /// it keeps its id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<String>,
    /// The build signature (`sign`) over the receipt's `id`, which hashes the rest of the text; left out of the text
    /// when `None`, and never part of the id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}
