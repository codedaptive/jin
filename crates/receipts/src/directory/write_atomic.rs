use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

/// Tells apart the temporary files of two writes one process makes at once (from two threads).
static NEXT: AtomicU64 = AtomicU64::new(0);

/// Writes `bytes` to `target` whole or not at all: a temporary file in `scratch_dir` (the store's `tmp/`, on the
/// same filesystem so the rename is atomic), synced to disk, then renamed onto `target`, whose parent is made if
/// missing. A write killed before the rename leaves nothing at `target`. The temporary file's name starts with
/// this process's id and a `-`, so `open_store` can tell a dead writer's leftovers from a live writer's file.
pub fn write_atomic(target: &Path, bytes: &[u8], scratch_dir: &Path) -> io::Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir_all(scratch_dir)?;
    let temp = scratch_dir.join(format!("{}-{}.part", process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let written = write_synced(&temp, bytes).and_then(|()| fs::rename(&temp, target));
    if written.is_err() {
        // The write already failed; a temporary file that cannot be removed now goes at the first `open_store` after this process ends.
        let _ = fs::remove_file(&temp);
    }
    written
}

fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}
