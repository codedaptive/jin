use crate::unwritten::Unwritten;
use std::io;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

pub(crate) fn wait_written(
    done: &Receiver<Result<(), Unwritten>>,
    deadline: Instant,
    stopped: &dyn Fn() -> bool,
) -> Result<(), Unwritten> {
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match done.recv_timeout(left.min(Duration::from_millis(10))) {
            Ok(result) => return result,
            Err(RecvTimeoutError::Disconnected) => {
                return Err(Unwritten::Failed(io::Error::other("the writer ended without an answer")));
            }
            Err(RecvTimeoutError::Timeout) => {
                if stopped() {
                    return Err(Unwritten::Stopped);
                }
                if Instant::now() >= deadline {
                    return Err(Unwritten::Blocked);
                }
            }
        }
    }
}
