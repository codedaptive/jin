use cjin_rows::{Row, RunEvidence};
use cjin_runner::Uncollected;

#[derive(Default)]
pub(crate) struct ToolListing {
    pub(crate) named: Vec<Uncollected>,
    pub(crate) test_files: Vec<(String, String)>,
    pub(crate) evidence: RunEvidence,
    pub(super) unfiled_reads: Vec<Row>,
}
