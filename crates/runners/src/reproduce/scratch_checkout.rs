//! `ScratchCheckout`: the clean checkout a reproduced run runs in (spec s14), in a new folder under the caller's
//! scratch folder.
//!
//! No sibling unit tests: it makes real folders and runs git, which a unit test may not. It is proved by
//! `tests/run_check/reproduce.rs` and `tests/run_check/reproduce_failed_checkout.rs`.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use ccvcslib::{GitVcs, Revision, Vcs};

/// Numbers the folders this process makes, so two reproduced runs at once never share one.
static NEXT_FOLDER: AtomicU64 = AtomicU64::new(0);

/// A folder `ScratchCheckout::make` created, holding the checkout at `checkout`. Dropping it removes the folder and
/// everything in it (`scratch_checkout_drop`), so it lasts exactly as long as its holder.
pub(crate) struct ScratchCheckout {
    /// The new folder under the caller's scratch folder.
    pub(crate) root: PathBuf,
    /// The checkout's top folder, inside `root`.
    pub(crate) checkout: PathBuf,
}

impl ScratchCheckout {
    /// Creates a new folder `reproduce-<pid>-<nanos>-<n>` under `scratch` (which must exist; it is never made or
    /// reused here) and makes the checkout there with ccvcslib's `make_working_copy_at`: a shared clone of the
    /// repository `repo_root` is in (objects borrowed, none copied) with `revision` checked out detached, its tracked
    /// files and nothing else. Nested repositories are not filled in. Any failure is an error with its reason, and
    /// the folder is removed (the drop).
    pub(crate) fn make(repo_root: &Path, revision: &Revision, scratch: &Path) -> Result<ScratchCheckout, String> {
        let root = new_folder(scratch)?;
        let made = ScratchCheckout { checkout: root.join("checkout"), root };
        GitVcs::default()
            .make_working_copy_at(repo_root, revision, &made.checkout)
            .map_err(|err| format!("could not make the clean checkout: {err}"))?;
        Ok(made)
    }
}

/// A new folder under `scratch`, made with `create_dir`, so one that already exists is never taken over.
fn new_folder(scratch: &Path) -> Result<PathBuf, String> {
    let failed = |err: std::io::Error| format!("could not make a folder under {}: {err}", scratch.display());
    loop {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
        let n = NEXT_FOLDER.fetch_add(1, Ordering::Relaxed);
        let root = scratch.join(format!("reproduce-{}-{nanos}-{n}", process::id()));
        match fs::create_dir(&root) {
            Ok(()) => return Ok(root),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(failed(err)),
        }
    }
}
