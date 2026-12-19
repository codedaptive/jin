use crate::watch_slow::watch_slow;
use std::io::Write;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Instant;

pub(crate) fn run_watched<T>(file: &str, run: impl FnOnce() -> T) -> T {
    std::thread::scope(|scope| {
        let (sender, receiver) = mpsc::channel::<()>();
        let start = Instant::now();
        scope.spawn(move || {
            watch_slow(
                file,
                || start.elapsed(),
                |d| !matches!(receiver.recv_timeout(d), Err(RecvTimeoutError::Timeout)),
                |line| {
                    let _ = writeln!(std::io::stderr(), "{line}");
                },
            );
        });
        let result = run();
        drop(sender);
        result
    })
}
