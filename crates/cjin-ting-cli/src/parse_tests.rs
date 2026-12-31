// codechi:test zut
use cjin_ting::{all_left_out, stale_names, NotReady, TestFile, TestListing, TingError};
use std::collections::BTreeSet;
use serde::Deserialize;

#[derive(Deserialize)]
struct Listing {
    tests: Option<Vec<Entry>>,
    #[serde(default, rename = "staleFiles")]
    stale_files: Vec<String>,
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

pub fn parse_tests(text: &str, left_out: &BTreeSet<String>) -> Result<(TestListing, Option<NotReady>), TingError> {
    let listing: Listing = serde_json::from_str(text).map_err(|e| TingError::Other(e.to_string()))?;
    if let (None, Some(message)) = (&listing.tests, listing.message) {
        return Err(TingError::NotReady(NotReady::Stale(message)));
    }
    let has_tests = listing.tests.is_some();
    let held = listing.completeness.as_ref().and_then(not_ready);
    let mut stale = listing.stale_files;
    let (named, stale_only) = listing.completeness.as_ref().map(named_stale).unwrap_or_default();
    stale.extend(named);
    if let Some(reason) = &held {
        if !has_tests || !stale_only {
            return Err(TingError::NotReady(reason.clone()));
        }
    }
    let tests = listing.tests.ok_or_else(|| TingError::Other("ccting tests answered without a tests list".into()))?;
    let mut seen = BTreeSet::new();
    stale.retain(|path| seen.insert(path.clone()));
    let held = held.filter(|_| !all_left_out(&stale, 0, left_out));
    Ok((TestListing {
        files: tests.into_iter().map(|entry| TestFile { path: entry.path, level: entry.level }).collect(),
        stale,
    }, held))
}

fn named_stale(completeness: &Completeness) -> (Vec<String>, bool) {
    let mut paths = Vec::new();
    let mut stale_only = !completeness.reasons.is_empty();
    for reason in &completeness.reasons {
        if reason.kind != "stale" {
            stale_only = false;
            continue;
        }
        match stale_names(&reason.detail) {
            Some(names) => paths.extend(names),
            None => stale_only = false,
        }
    }
    (paths, stale_only)
}

fn not_ready(completeness: &Completeness) -> Option<NotReady> {
    let had_reasons = !completeness.reasons.is_empty();
    if completeness.complete.unwrap_or(!had_reasons) {
        return None;
    }
    let text = completeness.reasons.iter().map(|reason| {
        if reason.detail.is_empty() { reason.kind.clone() } else { format!("{}: {}", reason.kind, reason.detail) }
    }).collect::<Vec<_>>().join("; ");
    Some(if completeness.reasons.iter().any(|reason| reason.kind == "cut-short") {
        NotReady::CutShort(text)
    } else if text.is_empty() {
        NotReady::Incomplete("complete: false".into())
    } else {
        NotReady::Incomplete(text)
    })
}
