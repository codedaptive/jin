use crate::{FileTime, SavedRun};
use std::time::SystemTime;

#[derive(Clone, Copy)]
pub struct UnsettledRun<'a> {
    pub runs: &'a [SavedRun<'a>],
    pub ended_at: SystemTime,
    pub runner: &'a str,
    pub root: &'a str,
    pub tools: &'a [(String, String)],
    pub files: &'a [FileTime<'a>],
    pub replaced: &'a [(String, Vec<String>)],
    pub kept: &'a [String],
}
