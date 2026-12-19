use crate::watched_syncs::watched_syncs;

pub fn end_watched_syncs() {
    let mut watched = watched_syncs();
    for mut child in watched.drain(..) {
        cjin_runner::stop_tree(&mut child);
    }
}
