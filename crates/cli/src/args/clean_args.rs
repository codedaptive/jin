//! CleanArgs: `ccjin clean`'s options.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// `ccjin clean`'s options: the age past which the store's logs and moved results files go, and how it answers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CleanArgs {
    /// `--older-than <time>`, in milliseconds; None for the default, 30 days.
    pub older_than_ms: Option<u64>,
    pub json: bool,
}
