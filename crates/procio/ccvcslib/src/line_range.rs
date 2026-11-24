//! `LineRange`: a run of lines in a file.

/// The lines from `start` up to but not including `end`, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineRange {
    /// The first line of the run, counted from 1.
    pub start: u32,
    /// The line after the last line of the run, counted from 1.
    pub end: u32,
}
