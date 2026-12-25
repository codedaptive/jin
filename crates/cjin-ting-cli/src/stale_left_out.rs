use crate::{checkpoint::checkpoint, CliTing};
use cjin_ting::all_left_out;
use std::collections::BTreeSet;
use std::time::Instant;

impl CliTing {
    pub(crate) fn stale_left_out(&self, count: u64, until: Instant, left_out: &BTreeSet<String>) -> bool {
        let Ok(Some((_, Some(names)))) = checkpoint(self, Some(until), self.catch_up.as_secs()) else {
            return false;
        };
        all_left_out(&names, count, left_out)
    }
}
