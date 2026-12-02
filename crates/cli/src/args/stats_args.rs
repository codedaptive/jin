//! StatsArgs: `ccjin stats`'s options.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

/// `ccjin stats`'s options: the window and how it answers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatsArgs {
    /// `--since <time>`, in milliseconds: how far back the window starts; None for the default, 7 days.
    pub since_ms: Option<u64>,
    pub json: bool,
}
