use crate::{UnsettledBuildReads, UnsettledBuildWrites, UnsettledListingOutcome};
use cjin_rows::Row;
use std::time::SystemTime;

#[derive(Clone, Copy)]
pub struct UnsettledListing<'a> {
    pub source: &'a str,
    pub key: &'a str,
    pub rows: &'a [Row],
    pub ended_at: SystemTime,
    pub outcome: UnsettledListingOutcome<'a>,
    pub build_reads: &'a [UnsettledBuildReads<'a>],
    pub build_writes: &'a [UnsettledBuildWrites<'a>],
}
