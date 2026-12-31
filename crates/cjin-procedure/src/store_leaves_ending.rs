use crate::late_store::late_store;
use crate::record_late_store::record_late_store;
use crate::window_end_order::window_end_order;
use cjin_discovery::MissingStore;
use cjin_report::Report;
use cjin_store::History;
use std::cmp::Ordering;
use std::time::{Duration, Instant};

pub(crate) fn store_leaves_ending(missing: &MissingStore, now: Duration, end: Option<Instant>, report: &mut Report) -> bool {
    if !missing.save_failed() && missing.read_budget_passed() {
        let at = Instant::now();
        let stop = end.unwrap_or(at);
        let within = cjin_runner::deadline().map(|deadline| elapsed_at(now, at, deadline));
        match window_end_order(elapsed_at(now, at, stop), within) {
            Ordering::Greater => return true,
            Ordering::Equal => {
                record_late_store(missing, stop, report);
                return true;
            }
            Ordering::Less => {}
        }
    }
    late_store(missing, now, end, None, report)
}

fn elapsed_at(now: Duration, at: Instant, when: Instant) -> Duration {
    match when.checked_duration_since(at) {
        Some(after) => now + after,
        None => now.saturating_sub(at.duration_since(when)),
    }
}
