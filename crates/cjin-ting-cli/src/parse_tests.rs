// codechi:test zut
use cjin_ting::{NotReady, TestFile, TingError};
use serde::Deserialize;

#[derive(Deserialize)]
struct Listing {
    tests: Option<Vec<Entry>>,
    message: Option<String>,
    completeness: Option<Completeness>,
}

#[derive(Deserialize)]
struct Entry {
    path: String,
    level: Option<String>,
}

#[derive(Deserialize)]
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

pub fn parse_tests(text: &str) -> Result<Vec<TestFile>, TingError> {
    let listing: Listing = serde_json::from_str(text).map_err(|e| TingError::Other(e.to_string()))?;
    if let (None, Some(message)) = (&listing.tests, listing.message) {
        return Err(TingError::NotReady(NotReady::Stale(message)));
    }
    if let Some(reason) = listing.completeness.and_then(not_ready) {
        return Err(TingError::NotReady(reason));
    }
    let tests = listing.tests.ok_or_else(|| TingError::Other("ccting tests answered without a tests list".into()))?;
    Ok(tests.into_iter().map(|entry| TestFile { path: entry.path, level: entry.level }).collect())
}

fn not_ready(Completeness { complete, reasons }: Completeness) -> Option<NotReady> {
    if complete.unwrap_or(reasons.is_empty()) {
        return None;
    }
    if reasons.is_empty() {
        return Some(NotReady::Incomplete("complete: false".into()));
    }
    let cut_short = reasons.iter().any(|reason| reason.kind == "cut-short");
    let text = reasons.into_iter().map(|Reason { kind, detail }| {
        if detail.is_empty() { kind } else { format!("{kind}: {detail}") }
    }).collect::<Vec<_>>().join("; ");
    Some(if cut_short { NotReady::CutShort(text) } else { NotReady::Incomplete(text) })
}
