use crate::{UnsettledBuildReads, UnsettledBuildWrites, UnsettledListingNote, UnsettledListingOutcome};
use cjin_rows::Row;
use std::time::{Instant, SystemTime};

#[derive(Clone, Copy)]
pub struct UnsettledListing<'a> {
    pub source: &'a str,
    pub key: &'a str,
    pub rows: &'a [Row],
    pub ended_at: SystemTime,
    pub ended_monotonic: Instant,
    pub outcome: Option<UnsettledListingOutcome<'a>>,
    pub note: Option<UnsettledListingNote<'a>>,
    pub build_reads: &'a [UnsettledBuildReads<'a>],
    pub build_writes: &'a [UnsettledBuildWrites<'a>],
}
