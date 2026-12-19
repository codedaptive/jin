use std::io::{self, Read};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

const CHUNK: usize = 64 * 1024;

pub(crate) fn spawn_reader<R: Read + Send + 'static>(mut r: R) -> (JoinHandle<io::Result<()>>, Arc<Mutex<Vec<u8>>>) {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&bytes);
    let handle = thread::spawn(move || {
        let mut chunk = vec![0; CHUNK];
        loop {
            match r.read(&mut chunk) {
                Ok(0) => return Ok(()),
                Ok(n) => sink.lock().unwrap_or_else(PoisonError::into_inner).extend_from_slice(&chunk[..n]),
                Err(err) if err.kind() == io::ErrorKind::Interrupted => {}
                Err(err) => return Err(err),
            }
        }
    });
    (handle, bytes)
}
