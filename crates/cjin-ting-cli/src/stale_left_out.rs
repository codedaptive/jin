use crate::{checkpoint::checkpoint, round_up_secs::round_up_secs, CliTing};
use cjin_ting::all_left_out;
use std::collections::BTreeSet;
use std::time::Instant;

impl CliTing {
    pub(crate) fn stale_left_out(&self, count: u64, until: Instant, left_out: &BTreeSet<String>) -> bool {
        let lasts = round_up_secs(until.saturating_duration_since(Instant::now()));
        let Ok(Some((_, Some(names)))) = checkpoint(self, Some(until), lasts) else {
            return false;
        };
        all_left_out(&names, count, left_out)
    }
}
