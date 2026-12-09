use std::io::{self, Write};
use std::path::Path;

use super::write_atomic_with;

/// Writes `bytes` to `target` whole or not at all, through `write_atomic_with`: a temporary file in `scratch_dir`
/// (the store's `tmp/`, on the same filesystem so the rename is atomic), synced to disk, then renamed onto `target`,
/// whose parent is made if missing. A write killed before the rename leaves nothing at `target`. The temporary
/// file's name starts with this process's id and a `-`, so `open_store` can tell a dead writer's leftovers from a
/// live writer's file.
pub fn write_atomic(target: &Path, bytes: &[u8], scratch_dir: &Path) -> io::Result<()> {
    write_atomic_with(target, scratch_dir, |file| file.write_all(bytes))
}
