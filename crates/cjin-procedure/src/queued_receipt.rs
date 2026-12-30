use cjin_store::Receipt;
use std::ops::Range;

pub(crate) struct QueuedReceipt {
    pub receipt: Receipt,
    pub kept: Vec<String>,
    pub previous: Option<Receipt>,
    pub runs: Range<usize>,
    pub left_out: usize,
    pub left_files: usize,
}
