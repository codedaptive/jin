//! Proved by the test in heartbeat_start_tests.rs: without the stop and join here, that test could read its buffer
//! before the line is written.

use super::Heartbeat;

impl Drop for Heartbeat {
    /// Stops the thread and waits for it, so every line it wrote is in the sink before the drop returns.
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
