//! `StopCause`: why Jin stopped a run's process tree.

/// Jin stopped the tree because the hang watch called it hung, or because it ran past its wall-clock limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StopCause {
    Hung,
    OverLimit,
}
