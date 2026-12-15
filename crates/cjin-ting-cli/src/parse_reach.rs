use cjin_ting::{Note, Reach, TingError};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    #[serde(default)]
    affected_tests: Vec<String>,
    #[serde(default)]
    test_levels: BTreeMap<String, String>,
    #[serde(default)]
    uncertain_tests: BTreeSet<String>,
    completeness: Completeness,
    #[serde(default)]
    stale_files: Vec<String>,
}

#[derive(Deserialize)]
struct Completeness {
    complete: bool,
    #[serde(default)]
    reasons: Vec<Reason>,
}

#[derive(Deserialize)]
struct Reason {
    kind: String,
    #[serde(default)]
    detail: String,
}

/// Reads an affected JSON report, including tests without declarations, Ting's completeness reasons and its stale
/// files. A report whose read never settled carries no tests and its `cut-short` reason.
pub fn parse_reach(text: &str) -> Result<Reach, TingError> {
    let mut report: Report = serde_json::from_str(text).map_err(|e| TingError::Other(e.to_string()))?;
    Ok(Reach {
        tests: report.affected_tests.into_iter().map(|path| {
            let level = report.test_levels.remove(&path);
            (path, level)
        }).collect(),
        uncertain: report.uncertain_tests,
        complete: report.completeness.complete,
        notes: report.completeness.reasons.into_iter().map(|r| Note { kind: r.kind, detail: r.detail }).collect(),
        stale: report.stale_files,
    })
}
