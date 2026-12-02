//! `Step`: what one `Tracer::step` found.
//!
//! No sibling unit tests: plain data. It is proved with `Tracer::step` by `tests/trace_linux.rs` on Linux.

/// The result of one wait for a tracee's change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// A change was handled (or the wait was interrupted): wait again at once.
    Event,
    /// No tracee has changed (only with `WNOHANG`).
    Idle,
    /// This thread has no child or tracee left to wait for.
    NoTracees,
}
