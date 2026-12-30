use crate::Uncollected;
use cjin_cases::FileRoles;
use cjin_rows::{Row, RunEvidence};

#[cfg(test)]
#[path = "discovery_tests.rs"]
mod discovery_tests;

#[derive(Default)]
pub struct Discovery {
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    pub ignored: Vec<String>,
    pub uncollected: Vec<Uncollected>,
    pub roles: FileRoles,
    pub evidence: RunEvidence,
}
