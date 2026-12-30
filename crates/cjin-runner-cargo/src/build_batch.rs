use cjin_runner::BuildRecords;

pub(super) struct BuildBatch {
    pub(super) roots: Vec<String>,
    pub(super) programs_only: bool,
    pub(super) records: BuildRecords,
}
