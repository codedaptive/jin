//! `HangWatch`: decides when a run is hung (spec s11): its output has not grown for a whole window and its
//! process tree used under 1% CPU across that window.

use std::collections::VecDeque;
use std::time::Duration;

/// The watch's state: the window, the output length last seen, and the readable CPU samples since it last changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HangWatch {
    pub(super) window: Duration,
    pub(super) output_len: Option<u64>,
    /// `(at, tree_cpu)` pairs, oldest first.
    pub(super) samples: VecDeque<(Duration, Duration)>,
}
