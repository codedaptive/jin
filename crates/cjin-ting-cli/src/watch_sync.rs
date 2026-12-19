use crate::watched_syncs::watched_syncs;
use std::process::Child;
use std::time::Duration;

pub(crate) fn watch_sync(child: Child) {
    let pid = child.id();
    watched_syncs().children.push(child);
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
    let Some(at) = watched.children.iter().position(|child| child.id() == pid) else {
        return false;
    };
    if matches!(watched.children[at].try_wait(), Ok(None)) {
        return true;
    }
    let _ = watched.children.swap_remove(at).wait();
    false
}
