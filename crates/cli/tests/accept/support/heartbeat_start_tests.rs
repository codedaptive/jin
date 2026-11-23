use std::io::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::Heartbeat;

/// A sink that appends everything written to it into a shared buffer the test reads afterwards.
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_heartbeat_dropped_before_its_period_has_written_its_line_once() {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let beat = Heartbeat::start(Duration::from_secs(3600), "beat".to_string(), Shared(Arc::clone(&buffer)));
    drop(beat);
    assert_eq!(*buffer.lock().unwrap(), b"beat\n");
}
