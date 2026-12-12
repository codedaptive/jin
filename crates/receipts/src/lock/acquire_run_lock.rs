use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::platform::now_ms;
use crate::process::process_started;

use super::{held_by_enclosing_run, queue_front, try_lock, wait_pause, LockHeld, NestedRun, RunLock};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Ticket(PathBuf);

impl Drop for Ticket {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn join(dir: &Path) -> io::Result<Ticket> {
    fs::create_dir_all(dir)?;
    let pid = std::process::id();
    let path = dir.join(format!("{:020}-{pid:010}-{:010}", now_ms(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let mut record = File::create_new(&path)?;
    let ticket = Ticket(path);
    let started = process_started(pid).map(|value| value.to_string()).unwrap_or_default();
    record.write_all(format!("{pid} {started}").as_bytes())?;
    Ok(ticket)
}

fn holder_since(file: &mut File, tmp: &Path) -> io::Result<Option<u64>> {
    let mut text = String::new();
    if file.rewind().is_err() || file.read_to_string(&mut text).is_err() {
        return Ok(None);
    }
    let mut fields = text.split_whitespace();
    if let Some(holder) = fields.next().and_then(|s| s.parse().ok()) {
        if held_by_enclosing_run(holder, tmp, std::env::var_os("CCJIN_RUN_TOKEN").as_deref()) {
            return Err(io::Error::other(NestedRun { holder }));
        }
    }
    Ok(fields.next().and_then(|s| s.parse().ok()))
}

pub(crate) fn acquire_run_lock(
    path: &Path,
    tmp: &Path,
    queue_dir: &Path,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
) -> io::Result<(LockHeld, Option<u64>)> {
    let mut file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)?;
    let start = Instant::now();
    let mut next_report = interval;
    let mut waited = !try_lock(&file)?;
    let mut held_since = if waited {
        holder_since(&mut file, tmp)?
    } else {
        file.unlock()?;
        None
    };
    let ticket = join(queue_dir)?;
    loop {
        if queue_front(queue_dir, &ticket.0)? {
            if try_lock(&file)? {
                break;
            }
            held_since = held_since.or(holder_since(&mut file, tmp)?);
        }
        waited = true;
        let elapsed = start.elapsed();
        if elapsed >= next_report {
            on_wait(elapsed);
            next_report = elapsed + interval;
        }
        thread::sleep(wait_pause(interval));
    }
    let taken = now_ms();
    drop(ticket);
    file.set_len(0)?;
    file.rewind()?;
    write!(file, "{} {taken}", std::process::id())?;
    file.flush()?;
    Ok((LockHeld { lock: RunLock { _file: file }, waited }, held_since))
}
