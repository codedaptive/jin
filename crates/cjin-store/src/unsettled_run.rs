use crate::{FileTime, SavedRun, UnsettledBuildReads, UnsettledBuildWrites};
use std::time::{Instant, SystemTime};

#[derive(Clone, Copy)]
pub struct UnsettledRun<'a> {
    pub runs: &'a [SavedRun<'a>],
    pub ended_at: SystemTime,
    pub ended_monotonic: Instant,
    pub runner: &'a str,
    pub root: &'a str,
    pub tools: &'a [(String, String)],
    pub files: &'a [FileTime<'a>],
    pub replaced: &'a [(String, Vec<String>)],
    pub kept: &'a [String],
    pub build_reads: &'a [UnsettledBuildReads<'a>],
    pub build_writes: &'a [UnsettledBuildWrites<'a>],
}
