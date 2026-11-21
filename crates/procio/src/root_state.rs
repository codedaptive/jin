//! `RootState`: where a run's own process stands, as one read of the process table shows it.

/// Running: listed and not a zombie. Ended: listed as a zombie, so it has exited but is not yet reaped, and its pid
/// and group id are still held. Missing: not listed, which a run's root should never be, since only `watch_run` and
/// `stop_tree` reap it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RootState {
    Running,
    Ended,
    Missing,
}
