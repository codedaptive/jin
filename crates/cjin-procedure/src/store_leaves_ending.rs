use crate::late_store::late_store;
use cjin_discovery::MissingStore;
use cjin_report::Report;
use cjin_store::History;
use std::time::{Duration, Instant};

pub(crate) fn store_leaves_ending(missing: &MissingStore, now: Duration, end: Option<Instant>, report: &mut Report) -> bool {
    (!missing.save_failed() && missing.read_budget_passed()) || late_store(missing, now, end, None, report)
}
