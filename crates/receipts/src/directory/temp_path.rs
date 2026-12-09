use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

/// Tells apart the temporary files one process makes at once (from two threads).
static NEXT: AtomicU64 = AtomicU64::new(0);

/// A fresh temporary file's path in `scratch_dir` (the store's `tmp/`): `<pid>-<n>.part`. It starts with this
/// process's id and a `-`, so `open_store` can tell a dead writer's leftovers from a live writer's file.
pub(crate) fn temp_path(scratch_dir: &Path) -> PathBuf {
    scratch_dir.join(format!("{}-{}.part", process::id(), NEXT.fetch_add(1, Ordering::Relaxed)))
}
