use crate::watched_syncs::watched_syncs;

pub fn end_watched_syncs() -> usize {
    let mut watched = watched_syncs();
    let ended = watched.stop_all();
    ended + std::mem::take(&mut watched.ended_on_stop)
}
