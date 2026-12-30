use cjin_rows::Row;
use std::time::{Instant, SystemTime};

#[derive(Debug, Clone, PartialEq)]
pub struct StagedListing {
    pub id: String,
    pub source: String,
    pub started: (SystemTime, Instant),
    pub reads: Vec<Row>,
}
