use crate::slow_line::slow_line;
use std::time::Duration;

#[cfg(test)]
#[path = "watch_slow_tests.rs"]
mod tests;

pub(crate) fn watch_slow(
    file: &str,
    mut clock: impl FnMut() -> Duration,
    mut wait: impl FnMut(Duration) -> bool,
    mut write: impl FnMut(String),
) {
    let mut due = Duration::from_secs(30);
    loop {
        let now = clock();
        if now >= due {
            write(slow_line(file, now));
            while due <= now {
                due *= 2;
            }
        } else if wait(due - now) {
            return;
        }
    }
}
