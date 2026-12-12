use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::platform::now_ms;
use crate::process::process_started;

use super::{
    held_by_enclosing_run, holder_identity, lock_busy, queue_front, try_lock, wait_pause, HeldRunLock,
    LockHeld, NestedRun, RunLock, Ticket,
};

static NEXT: AtomicU64 = AtomicU64::new(0);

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

pub(crate) fn acquire_run_lock(
    path: &Path,
    lock_name: &str,
    tmp: &Path,
    queue_dir: &Path,
    holder: &Path,
    interval: Duration,
    on_wait: &mut dyn FnMut(Duration),
) -> io::Result<(HeldRunLock, Option<u64>)> {
    let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)?;
    let start = Instant::now();
    let mut next_report = interval;
    let mut waited = false;
    let mut held_since = None;
    let ticket = join(queue_dir)?;
    loop {
        if queue_front(queue_dir, &ticket.0)? && try_lock(&file)? {
            break;
        }
        if let Some((pid, taken)) = holder_identity(holder) {
            let enclosing = held_by_enclosing_run(pid, tmp, std::env::var_os("CCJIN_RUN_TOKEN").as_deref());
            if enclosing && lock_busy(&file)? {
                return Err(io::Error::other(NestedRun { holder: pid, lock: lock_name.to_owned() }));
            }
            if !enclosing {
                held_since = held_since.or(Some(taken));
            }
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
    let guard = HeldRunLock {
        held: LockHeld { lock: RunLock { _file: file }, waited },
        holder: holder.to_path_buf(),
    };
    if let Some(parent) = holder.parent() {
        fs::create_dir_all(parent)?;
    }
    let pid = std::process::id();
    let started = process_started(pid).map_or_else(|| "-".to_owned(), |value| value.to_string());
    fs::write(holder, format!("{pid} {taken} {started}"))?;
    Ok((guard, held_since))
}
