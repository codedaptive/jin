use std::process::Child;
use std::time::Duration;

pub(crate) fn watch_sync(mut child: Child) {
    std::thread::spawn(move || loop {
        if cjin_runner::stop_requested() {
            cjin_runner::stop_tree(&mut child);
            return;
        }
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    });
}
