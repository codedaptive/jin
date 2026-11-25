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

/// Makes `tensile-home-<pid>-<nanos>-<counter>` under the system temp folder, and its `tmp` subfolder (the run's
/// TMPDIR, and TEMP and TMP on Windows). On unix both are mode 0700 so no other user can read or plant files in
/// them. On Windows no mode is set: the temp folder is normally the user's own (under their profile), and the new
/// folders inherit its access list. The folder is made with `create`, never `create_all`, so an existing folder is
/// never reused: a name already taken is an error. When the `tmp` subfolder cannot be made, the home is removed
/// again before the error is returned.
pub(crate) fn make_scratch_home() -> io::Result<PathBuf> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let name = format!("tensile-home-{}-{nanos}-{}", std::process::id(), NEXT_HOME.fetch_add(1, Ordering::Relaxed));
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
    Ok(home)
}
