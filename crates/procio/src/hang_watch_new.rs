//! `HangWatch::new`: a watch with no samples yet.

use std::collections::VecDeque;
use std::time::Duration;

use crate::hang_watch::HangWatch;

impl HangWatch {
    /// A watch that calls a run hung after `window` of no output and under 1% CPU.
    pub(crate) fn new(window: Duration) -> Self {
        HangWatch { window, output_len: None, heard: Duration::ZERO, samples: VecDeque::new() }
    }
}
