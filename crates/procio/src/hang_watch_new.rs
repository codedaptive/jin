//! `HangWatch::new`: a watch with no samples yet.

use std::collections::VecDeque;
use std::time::Duration;

use crate::hang_watch::HangWatch;

impl HangWatch {
    pub(crate) fn new(window: Duration) -> Self {
        HangWatch { window, output_len: None, samples: VecDeque::new() }
    }
}
