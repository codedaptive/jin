//! `ScratchCheckout`: the clean checkout a reproduced run runs in (spec s14), in a new folder under the caller's
//! scratch folder.
//!
//! No sibling unit tests: it makes real folders and runs git, which a unit test may not. It is proved by
//! `tests/run_check/reproduce.rs`.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use procio::Oid;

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
    /// reused here), clones `repo_root` into it with `git clone --shared --no-checkout` (objects borrowed through
    /// alternates, none copied) and checks out `oid` detached: the commit's tracked files and nothing else.
    /// Submodules are not initialised. Any failure is an error with its reason, and the folder is removed (the drop).
    pub(crate) fn make(repo_root: &Path, oid: &Oid, scratch: &Path) -> Result<ScratchCheckout, String> {
        let source = std::path::absolute(repo_root)
            .map_err(|err| format!("could not read the path {}: {err}", repo_root.display()))?;
        let root = new_folder(scratch)?;
        let made = ScratchCheckout { checkout: root.join("checkout"), root };
        let clone = ["clone", "--quiet", "--shared", "--no-checkout", "--"].map(OsString::from);
        git(&made.root, clone.into_iter().chain([source.into_os_string(), "checkout".into()]).collect())?;
        let detach = ["-c", "advice.detachedHead=false", "checkout", "--quiet", "--detach", oid.as_str()];
        git(&made.checkout, detach.map(OsString::from).to_vec())?;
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

/// Runs `git -C <dir> <args>` (a relative path in `args` is read from `dir`) through procio's `git_cmd`, which clears
/// the variables that would point git at another repository, index or object store. A git that could not start or
/// exited other than 0 is an error in git's words.
fn git(dir: &Path, args: Vec<OsString>) -> Result<(), String> {
    let cmd = procio::git_cmd(dir, args);
    let out = procio::run(&cmd).map_err(|err| format!("could not make the clean checkout: {err}"))?;
    if out.code == Some(0) {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let code = out.code.map_or("by a signal".to_owned(), |code| code.to_string());
    Err(format!("could not make the clean checkout: git exited {code}: {}", stderr.trim()))
}
