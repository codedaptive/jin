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
use std::sync::Once;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::note_removal::note_removal;
use crate::own_start::own_start;
use crate::sweep_temp::sweep_temp;
use crate::NoTempFolder;

static NEXT_HOME: AtomicU64 = AtomicU64::new(0);
static SWEPT: Once = Once::new();

pub(crate) fn make_scratch_home() -> Result<PathBuf, NoTempFolder> {
    let parent = std::env::temp_dir();
    SWEPT.call_once(|| sweep_temp(&parent, "jin-home-", 4));
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let count = NEXT_HOME.fetch_add(1, Ordering::Relaxed);
    let home = parent.join(format!("jin-home-{}-{}-{nanos}-{count}", std::process::id(), own_start()));
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    let fault = |error: io::Error| NoTempFolder {
        folder: parent.clone(),
        kind: error.kind(),
        message: error.to_string(),
    };
    builder.create(&home).map_err(fault)?;
    if let Err(error) = builder.create(home.join("tmp")) {
        note_removal(&home, fs::remove_dir(&home));
        return Err(fault(error));
    }
    #[cfg(unix)]
    let home = home.canonicalize().unwrap_or(home);
    Ok(home)
}
