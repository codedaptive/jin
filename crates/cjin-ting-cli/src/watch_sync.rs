use std::process::Child;
use std::time::Instant;

pub(crate) fn watch_sync(mut child: Child, mut family: cjin_runner::Family, until: Option<Instant>) {
    std::thread::spawn(move || {
        let _ = family.wait(&mut child, until);
    });
}
