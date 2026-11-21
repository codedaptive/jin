//! Verdict: what one check's answer is.

/// The verdict of one check, in the order the summary line counts them. The default is `Unproven`: a check with no
/// answer yet is never taken as proven.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Verdict {
    Proven,
    Failed,
    NoTests,
    Hung,
    Broken,
    NotAvailable,
    #[default]
    Unproven,
}
