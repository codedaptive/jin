use cjin_rows::{Row, RunEvidence};
use std::time::{Instant, SystemTime};

#[derive(Debug, Clone, PartialEq)]
pub struct StagedListing {
    pub id: String,
    pub source: String,
    pub started: (SystemTime, Instant),
    pub reads: Vec<Row>,
    pub evidence: RunEvidence,
    pub unwatched_link: Option<String>,
}
