//! `make_scratch_home`: make a new, empty home folder for one clean run.
//!
//! No sibling unit tests: it makes real folders, which a unit test may not. It is proved by the integration tests
//! in `tests/run_clean_home.rs`.

use std::fs::{self, DirBuilder};
use std::io;
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_HOME: AtomicU64 = AtomicU64::new(0);

pub(crate) fn make_scratch_home() -> io::Result<PathBuf> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let name = format!("jin-home-{}-{nanos}-{}", std::process::id(), NEXT_HOME.fetch_add(1, Ordering::Relaxed));
    let home = std::env::temp_dir().join(name);
    // Only unix sets a mode, so on Windows the builder is never changed after it is made.
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(&home)?;
    if let Err(error) = builder.create(home.join("tmp")) {
        let _ = fs::remove_dir(&home);
        return Err(error);
    }
    #[cfg(unix)]
    let home = home.canonicalize().unwrap_or(home);
    Ok(home)
}
