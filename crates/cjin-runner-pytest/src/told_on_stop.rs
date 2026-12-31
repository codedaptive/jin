use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub(crate) fn told_on_stop<T>(marker: &std::path::Path, run: impl FnOnce() -> T) -> T {
    if !cfg!(windows) {
        return run();
    }
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                if cjin_runner::stop_requested() {
                    let _ = std::fs::write(marker, b"");
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        let _finish = Finish(&done);
        run()
    })
}

struct Finish<'a>(&'a AtomicBool);

impl Drop for Finish<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}
