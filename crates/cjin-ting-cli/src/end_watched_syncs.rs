use crate::watched_syncs::watched_syncs;

pub fn end_watched_syncs() -> usize {
    let mut watched = watched_syncs();
    let mut ended = 0;
    for mut child in watched.drain(..) {
        if matches!(child.try_wait(), Ok(None)) {
            ended += 1;
        }
        cjin_runner::stop_tree(&mut child);
    }
    ended
}
