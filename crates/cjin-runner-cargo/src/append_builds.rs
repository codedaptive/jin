use crate::build_batch::BuildBatch;
use cjin_runner::BuildRecords;

pub(super) fn append_builds(records: &mut BuildRecords, batches: impl IntoIterator<Item = BuildBatch>) {
    for batch in batches {
        records.reads.extend(batch.records.reads);
        records.writes.extend(batch.records.writes);
    }
}
