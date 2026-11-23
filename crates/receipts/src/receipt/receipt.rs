use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{CheckPart, CodePart, LogPart, Outcome, TestsPart, TimePart};

/// One receipt (spec s7): what ran, against which code, with which tools, the verdict and where the evidence
/// is. The field names are its JSON keys.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Receipt {
    /// The first 16 hex of the SHA-256 of the text without `id`; set by `seal_receipt` or `seal_full_receipt`.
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
    /// `all` in milestone 1.
    pub selection: String,
    pub time: TimePart,
    pub log: LogPart,
}
