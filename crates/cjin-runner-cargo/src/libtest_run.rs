use std::ops::Range;

pub(crate) struct LibtestRun {
    pub cases: Range<usize>,
    pub args: Vec<String>,
}
