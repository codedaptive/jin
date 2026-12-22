use std::process::Child;

pub(crate) fn stop_sync(mut child: Child, mut family: cjin_runner::Family) {
    if let Ok(Some(_)) = child.try_wait() {
        return;
    }
    family.stop(&mut child);
    let _ = family.wait(&mut child, None);
}
