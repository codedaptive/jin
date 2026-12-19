use crate::{join_syncs::join_syncs, watched_syncs::watched_syncs};

pub fn end_runs_on_stop() -> usize {
    join_syncs();
    std::mem::take(&mut watched_syncs().ended_on_stop)
}
