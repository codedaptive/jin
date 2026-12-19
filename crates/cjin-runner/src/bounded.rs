use crate::stop_family::stop_family;
use std::io::Read;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

pub struct Pipes {
    read: Vec<(std::sync::Arc<std::sync::Mutex<Vec<u8>>>, std::thread::JoinHandle<()>)>,
}

impl Pipes {
    pub fn merged(pipe: impl Read + Send + 'static) -> Pipes {
        Pipes { read: vec![reader(pipe)] }
    }

    pub fn take(child: &mut Child) -> Pipes {
        let empty = || (std::sync::Arc::new(std::sync::Mutex::new(Vec::new())), std::thread::spawn(|| {}));
        let out = child.stdout.take().map_or_else(empty, reader);
        let err = child.stderr.take().map_or_else(empty, reader);
        Pipes { read: vec![out, err] }
    }

    pub fn watched(child: &mut Child, ends: fn(&str) -> bool) -> (Pipes, Watch) {
        let watch = Watch(std::sync::Arc::new(std::sync::Mutex::new(Instant::now())));
        let empty = || (std::sync::Arc::new(std::sync::Mutex::new(Vec::new())), std::thread::spawn(|| {}));
        let out = child.stdout.take().map_or_else(empty, |pipe| watching(pipe, ends, watch.clone()));
        let err = child.stderr.take().map_or_else(empty, |pipe| watching(pipe, ends, watch.clone()));
        (Pipes { read: vec![out, err] }, watch)
    }

    pub fn finish(self) -> (Vec<u8>, Vec<u8>) {
        let now = Instant::now();
        let mut end = now + procio::PIPE_GRACE;
        if let Some(bound) = crate::deadline() {
            end = end.min(bound.max(now + Duration::from_millis(100)));
        }
        while self.read.iter().any(|(_, handle)| !handle.is_finished()) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
        let mut texts = self.read.into_iter().map(|(text, _)| std::mem::take(&mut *text.lock().unwrap_or_else(|e| e.into_inner())));
        (texts.next().unwrap_or_default(), texts.next().unwrap_or_default())
    }
}

#[derive(Clone)]
pub struct Watch(std::sync::Arc<std::sync::Mutex<Instant>>);

impl Watch {
    pub(crate) fn quiet(&self) -> Duration {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).elapsed()
    }

    fn heard(&self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
    }
}

pub fn own_group(command: &mut Command) -> &mut Command {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    command
}

pub fn stop_tree(child: &mut Child) {
    stop_family(child, &mut crate::Family::default());
}

fn reader(mut pipe: impl Read + Send + 'static) -> (std::sync::Arc<std::sync::Mutex<Vec<u8>>>, std::thread::JoinHandle<()>) {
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

fn watching(mut pipe: impl Read + Send + 'static, ends: fn(&str) -> bool, watch: Watch) -> (std::sync::Arc<std::sync::Mutex<Vec<u8>>>, std::thread::JoinHandle<()>) {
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
