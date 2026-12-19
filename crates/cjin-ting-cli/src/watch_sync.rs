use crate::held::Held;
use crate::watched_syncs::watched_syncs;
use std::time::Duration;

pub(crate) fn watch_sync(held: Held) {
    let pid = held.child.id();
    watched_syncs().children.push(held);
    std::thread::spawn(move || {
        while still_running(pid) {
            if cjin_runner::stop_requested() {
                let mut watched = watched_syncs();
                let ended = watched.stop_all();
                watched.ended_on_stop += ended;
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });
}

fn still_running(pid: u32) -> bool {
    let mut watched = watched_syncs();
    let Some(at) = watched.children.iter().position(|held| held.child.id() == pid) else {
        return false;
    };
    if matches!(watched.children[at].child.try_wait(), Ok(None)) {
        return true;
    }
    let _ = watched.children.swap_remove(at).child.wait();
    false
}
