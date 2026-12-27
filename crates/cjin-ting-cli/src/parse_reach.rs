use crate::{not_read_in_time::not_read_in_time, preview::preview, required_fields::required_fields};
use cjin_ting::{NotReady, Note, Reach, TingError};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    affected_tests: Option<Vec<String>>,
    #[serde(default)]
    test_levels: BTreeMap<String, String>,
    #[serde(default)]
    uncertain_tests: BTreeSet<String>,
    completeness: Option<Completeness>,
    #[serde(default)]
    stale_files: Vec<String>,
}

#[derive(Default, Deserialize)]
struct Completeness {
    complete: Option<bool>,
    #[serde(default)]
    reasons: Vec<Reason>,
}

#[derive(Deserialize)]
struct Reason {
    kind: String,
    #[serde(default)]
    detail: String,
}

pub fn parse_reach(text: &str) -> Result<Reach, TingError> {
    let unknown = || TingError::NotReady(NotReady::Incomplete(format!(
        "ccting affected gave a state Jin does not know: {}", preview(text)
    )));
    let value: serde_json::Value = serde_json::from_str(text)
        .map_err(|_| TingError::NotReady(NotReady::PlainText(preview(text).into())))?;
    let read = ["affectedTests", "testLevels", "uncertainTests", "completeness", "staleFiles"];
    let late = not_read_in_time(&value, &read.map(|name| (name, name))).ok_or_else(unknown)?;
    let mut report: Report = serde_json::from_value(value).map_err(|_| unknown())?;
    let Completeness { complete, reasons } = report.completeness.unwrap_or_default();
    let mut notes: Vec<_> = reasons.into_iter().map(|r| Note { kind: r.kind, detail: r.detail }).collect();
    let fields = [("affectedTests", report.affected_tests.is_none()), ("completeness", complete.is_none())];
    if let Err(missing) = required_fields("affected", &fields, &late) {
        notes.retain(|note| note.kind != "stale");
        let reach = Reach { notes, ..Reach::default() };
        return Err(TingError::NotReady(reach.not_ready(&BTreeSet::new()).unwrap_or(missing)));
    }
    Ok(Reach {
        tests: report.affected_tests.unwrap_or_default().into_iter().map(|path| {
            let level = report.test_levels.remove(&path);
            (path, level)
        }).collect(),
        uncertain: report.uncertain_tests,
        complete: complete.unwrap_or_default(),
        notes,
        stale: report.stale_files,
    })
}
