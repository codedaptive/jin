use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::tests_text::TestsText;
use super::time_text::TimeText;
use super::{CheckPart, CodePart, Durations, FailingTest, LogPart, Outcome, Reach};

/// The receipt's JSON text, where a time that is not measured has no number and tests that are not counted have no
/// counts: `Receipt`'s fields in its order, with `tests` as `TestsText` and `time` as `TimeText`. `Serialize for
/// Receipt` and `Deserialize for Receipt` go through it; the field names are the keys.
#[derive(Serialize, Deserialize)]
pub(super) struct ReceiptMirror {
    pub(super) id: String,
    pub(super) check: CheckPart,
    pub(super) code: CodePart,
    pub(super) platform: String,
    pub(super) tools: BTreeMap<String, String>,
    pub(super) machine: String,
    pub(super) outcome: Outcome,
    pub(super) tests: TestsText,
    /// Left out when empty, so a receipt without it keeps its id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) flaky: Vec<FailingTest>,
    pub(super) selection: String,
    /// Left out when `None`, so a receipt without it keeps its id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) reach: Option<Reach>,
    /// Left out when `None`, so a receipt without it keeps its id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) only: Option<Vec<String>>,
    pub(super) time: TimeText,
    /// Left out when `None`, so a receipt without it keeps its id; with it, `time` follows its words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) durations: Option<Durations>,
    pub(super) log: LogPart,
    /// Left out when `None`, so a receipt without it keeps its id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) build: Option<String>,
    /// Left out when `None`, and never part of the id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) signature: Option<String>,
}
