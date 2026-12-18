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
    if let Some(tests) = listing.tests {
        return Ok(tests.into_iter().map(|entry| TestFile { path: entry.path, level: entry.level }).collect());
    }
    if let Some(message) = listing.message {
        return Err(TingError::NotReady(NotReady::Stale(message)));
    }
    if let Some(report) = listing.completeness.filter(|r| !r.reasons.is_empty()) {
        let reasons: Vec<_> = report.reasons.into_iter().map(|Reason { kind, detail }| {
            if detail.is_empty() { kind } else { format!("{kind}: {detail}") }
        }).collect();
        return Err(TingError::NotReady(NotReady::CutShort(reasons.join("; "))));
    }
    Err(TingError::Other("ccting tests answered without a tests list".into()))
}
