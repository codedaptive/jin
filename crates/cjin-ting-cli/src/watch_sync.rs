use std::process::Child;
use std::time::Instant;

pub(crate) fn watch_sync(mut child: Child, until: Option<Instant>) {
    std::thread::spawn(move || {
        let _ = cjin_runner::wait_stoppable(&mut child, until);
    });
}
