use std::sync::mpsc::Sender;
use std::thread::JoinHandle;

/// A line written to a sink at once and then once every period until the Heartbeat is dropped, so a case that waits
/// silent on purpose still shows whoever watches its output that it is alive.
pub struct Heartbeat {
    /// Sending on it, or dropping it, ends the thread's wait at once.
    pub(super) stop: Sender<()>,
    /// The writing thread; taken and joined on drop.
    pub(super) thread: Option<JoinHandle<()>>,
}
