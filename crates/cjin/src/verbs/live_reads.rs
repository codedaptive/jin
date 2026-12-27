use cjin_store::{answering, Observation, Recorded};

pub(super) fn live_reads(records: &[Recorded]) -> Option<Vec<&Observation>> {
    let (cut, reads) = answering(records);
    if cut.is_some() && reads.is_empty() { None } else { Some(reads) }
}
