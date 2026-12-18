// codechi:test zut
use cjin_ting::{TestFile, TingError};
use serde::Deserialize;

#[derive(Deserialize)]
struct Listing {
    tests: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    path: String,
    level: Option<String>,
}

/// Reads a tests JSON report in listing order.
pub fn parse_tests(text: &str) -> Result<Vec<TestFile>, TingError> {
    let listing: Listing = serde_json::from_str(text).map_err(|e| TingError::Other(e.to_string()))?;
    Ok(listing.tests.into_iter().map(|entry| TestFile { path: entry.path, level: entry.level }).collect())
}
