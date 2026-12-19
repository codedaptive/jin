use std::process::Child;
use std::time::Instant;

pub(crate) fn watch_sync(mut child: Child, mut family: cjin_runner::Family, until: Option<Instant>) {
    let handle = std::thread::spawn(move || {
        matches!(family.wait(&mut child, until), Ok(cjin_runner::WaitEnd::Stopped))
    });
    crate::watched_syncs::watched_syncs().handles.push(handle);
}
