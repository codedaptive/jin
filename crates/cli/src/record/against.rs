//! Against: what a reproduce is compared with.
//! No sibling test: it only declares a plain enum, which has no behaviour a test could fail on.
use receipts::{FullReceipt, Number};

/// What `ccjin reproduce` compares its run with (spec s14): the receipt it repeats, or a number claimed elsewhere. The
/// receipt is boxed because it is far larger than a number.
#[derive(Debug, Clone, PartialEq)]
pub enum Against {
    Receipt(Box<FullReceipt>),
    Claim(Number),
}
