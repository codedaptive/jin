use crate::{UnsettledBuildReads, UnsettledBuildWrites};
use cjin_rows::Row;
use std::time::SystemTime;

mod read_stamp;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingBuilds {
    pub ended_at: SystemTime,
    pub reads: Vec<(String, String, Vec<Row>)>,
    pub writes: Vec<(String, Vec<String>)>,
}

impl PendingBuilds {
    pub(crate) fn of(
        ended_at: SystemTime,
        reads: &[UnsettledBuildReads<'_>],
        writes: &[UnsettledBuildWrites<'_>],
    ) -> PendingBuilds {
        PendingBuilds {
            ended_at,
            reads: reads.iter().map(|read| (read.unit.into(), read.artifact.into(), read.rows.to_vec())).collect(),
            writes: writes.iter().map(|write| (write.unit.into(), write.files.to_vec())).collect(),
        }
    }
}

#[cfg(test)]
#[path = "pending_builds_tests.rs"]
mod tests;
