use crate::{Drained, Watch};
use std::io::Read;
use std::process::Child;
use std::time::Instant;

type Reader = (std::sync::Arc<std::sync::Mutex<Vec<u8>>>, std::thread::JoinHandle<()>);

pub struct Pipes {
    read: Vec<Reader>,
    ids: Vec<u64>,
}

impl Pipes {
    pub fn merged(pipe: impl Read + Send + 'static, id: Option<u64>) -> Pipes {
        Pipes { read: vec![reader(pipe)], ids: id.into_iter().collect() }
    }

    #[cfg(test)]
    pub(crate) fn none() -> Pipes {
        Pipes { read: Vec::new(), ids: Vec::new() }
    }

    pub fn take(child: &mut Child) -> Pipes {
        let ids = pipe_ids(child);
        let empty = || (std::sync::Arc::new(std::sync::Mutex::new(Vec::new())), std::thread::spawn(|| {}));
        let out = child.stdout.take().map_or_else(empty, reader);
        let err = child.stderr.take().map_or_else(empty, reader);
        Pipes { read: vec![out, err], ids }
    }

    pub fn watched(child: &mut Child, ends: fn(&str) -> bool) -> (Pipes, Watch) {
        let watch = Watch::default();
        let ids = pipe_ids(child);
        let empty = || (std::sync::Arc::new(std::sync::Mutex::new(Vec::new())), std::thread::spawn(|| {}));
        let out = child.stdout.take().map_or_else(empty, |pipe| watching(pipe, ends, watch.clone()));
        let err = child.stderr.take().map_or_else(empty, |pipe| watching(pipe, ends, watch.clone()));
        (Pipes { read: vec![out, err], ids }, watch)
    }

    pub fn finish(self) -> (Vec<u8>, Vec<u8>) {
        let d = self.drain();
        (d.stdout, d.stderr)
    }

    pub(crate) fn drain_waiting(self, wait: impl FnOnce(&mut dyn FnMut() -> bool)) -> Drained {
        let held = {
            let mut readers_done = || self.read.iter().all(|(_, handle)| handle.is_finished());
            wait(&mut readers_done);
            !readers_done()
        };
        let mut texts = self.read.into_iter().map(|(text, _)| {
            std::mem::take(&mut *text.lock().unwrap_or_else(|e| e.into_inner()))
        });
        Drained {
            stdout: texts.next().unwrap_or_default(),
            stderr: texts.next().unwrap_or_default(),
            held,
            holders: if held { procio::read_holders(&self.ids) } else { Vec::new() },
        }
    }

    pub fn drain(self) -> Drained {
        let now = Instant::now();
        let end = crate::git_until::git_until(now, procio::PIPE_GRACE, crate::deadline()).0;
        self.drain_waiting(|done| {
            procio::drain_pipes(done, end.saturating_duration_since(Instant::now()));
        })
    }
}

fn pipe_ids(child: &Child) -> Vec<u64> {
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        let out = child.stdout.as_ref().map(AsRawFd::as_raw_fd);
        let err = child.stderr.as_ref().map(AsRawFd::as_raw_fd);
        [out, err].into_iter().flatten().filter_map(procio::pipe_id).collect()
    }
    #[cfg(not(unix))]
    {
        let _ = child;
        Vec::new()
    }
}

fn reader(mut pipe: impl Read + Send + 'static) -> Reader {
    let text = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = text.clone();
    let handle = std::thread::spawn(move || {
        let mut chunk = [0u8; 8192];
        while let Ok(n) = pipe.read(&mut chunk) {
            if n == 0 {
                break;
            }
            kept.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(&chunk[..n]);
        }
    });
    (text, handle)
}

fn watching(mut pipe: impl Read + Send + 'static, ends: fn(&str) -> bool, watch: Watch) -> Reader {
    let text = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let kept = text.clone();
    let handle = std::thread::spawn(move || {
        let mut chunk = [0u8; 8192];
        let mut line = Vec::new();
        while let Ok(n) = pipe.read(&mut chunk) {
            if n == 0 {
                break;
            }
            for &byte in &chunk[..n] {
                if byte != b'\n' {
                    line.push(byte);
                    continue;
                }
                if ends(&String::from_utf8_lossy(&line)) {
                    watch.heard();
                }
                line.clear();
            }
            kept.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(&chunk[..n]);
        }
    });
    (text, handle)
}

#[cfg(test)]
#[path = "pipes_tests.rs"]
mod tests;
