use crate::watched_syncs::watched_syncs;
use std::process::Child;

pub(crate) fn stop_sync(mut child: Child, mut family: cjin_runner::Family) {
    if !matches!(child.try_wait(), Ok(None)) {
        return;
    }
    family.stop(&mut child);
    if cjin_runner::stop_requested() {
        watched_syncs().ended_on_stop += 1;
    }
}
