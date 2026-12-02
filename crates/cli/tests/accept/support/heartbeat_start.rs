use std::io::Write;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use super::Heartbeat;

impl Heartbeat {
    /// Starts a thread that writes `line` and a newline to `sink` and flushes it, then waits `every` before writing it
    /// again. Writing comes before the wait, so the first line is always written. A write or flush error is ignored: a
    /// lost heartbeat line must never fail the case.
    pub fn start(every: Duration, line: String, mut sink: impl Write + Send + 'static) -> Heartbeat {
        let (stop, stopped) = mpsc::channel();
        let text = format!("{line}\n");
        let thread = thread::spawn(move || loop {
            let _ = sink.write_all(text.as_bytes());
            let _ = sink.flush();
            match stopped.recv_timeout(every) {
                Err(RecvTimeoutError::Timeout) => {}
                Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
            }
        });
        Heartbeat { stop, thread: Some(thread) }
    }
}
