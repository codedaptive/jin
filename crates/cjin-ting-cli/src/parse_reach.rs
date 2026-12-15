use cjin_ting::{Reach, TingError};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    affected_tests: Vec<String>,
    #[serde(default)]
    test_levels: BTreeMap<String, String>,
    #[serde(default)]
    uncertain_tests: BTreeSet<String>,
    completeness: Completeness,
}

#[derive(Deserialize)]
struct Completeness {
    complete: bool,
}

/// Reads an affected JSON report, including tests without declarations.
pub fn parse_reach(text: &str) -> Result<Reach, TingError> {
    let mut report: Report = serde_json::from_str(text).map_err(|e| TingError::Other(e.to_string()))?;
    Ok(Reach {
        tests: report.affected_tests.into_iter().map(|path| {
            let level = report.test_levels.remove(&path);
            (path, level)
        }).collect(),
        uncertain: report.uncertain_tests,
        complete: report.completeness.complete,
    })
}
