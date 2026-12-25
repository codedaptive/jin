use crate::CliTing;
use std::time::Instant;

impl CliTing {
    pub(crate) fn within(&self, until: Instant) -> Instant {
        self.deadline.map_or(until, |deadline| deadline.min(until))
    }
}
