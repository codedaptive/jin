use crate::{build_time_after, PendingBuilds};

impl PendingBuilds {
    pub fn read_stamp(&self) -> String {
        build_time_after(None, self.ended_at)
    }
}

#[cfg(test)]
#[path = "read_stamp_tests.rs"]
mod tests;
