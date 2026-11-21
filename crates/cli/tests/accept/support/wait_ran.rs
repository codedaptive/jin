use std::io::Read;
use std::process::Child;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::Ran;

/// How often the child is polled for its exit.
const POLL: Duration = Duration::from_millis(50);
/// How long, after the child is gone, a stream may stay open: a grandchild that kept the pipe would otherwise hold
/// the case forever. What it printed so far is kept.
const DRAIN_GRACE: Duration = Duration::from_secs(5);

/// A stream read on its own thread: the bytes so far, and a signal when it reached its end.
struct Drain {
    bytes: Arc<Mutex<Vec<u8>>>,
    ended: Receiver<()>,
}

/// Waits for `child`, reading both its pipes as it goes. Past `limit` the child is killed and the code is None.
pub fn wait_ran(mut child: Child, limit: Duration) -> Ran {
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());
    let started = Instant::now();
    let code = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) if started.elapsed() < limit => thread::sleep(POLL),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    Ran { code, stdout: text(out), stderr: text(err) }
}

fn drain(pipe: Option<impl Read + Send + 'static>) -> Drain {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let (done, ended) = mpsc::channel();
    let sink = Arc::clone(&bytes);
    thread::spawn(move || {
        if let Some(mut pipe) = pipe {
            let mut chunk = [0u8; 8192];
            while let Ok(n @ 1..) = pipe.read(&mut chunk) {
                sink.lock().expect("drain buffer").extend_from_slice(&chunk[..n]);
            }
        }
        let _ = done.send(());
    });
    Drain { bytes, ended }
}

fn text(drain: Drain) -> String {
    let _ = drain.ended.recv_timeout(DRAIN_GRACE);
    let bytes = drain.bytes.lock().expect("drain buffer");
    String::from_utf8_lossy(&bytes).into_owned()
}
