//! `TempDir`: a fresh folder for one test, removed when dropped. For unit and integration tests alike.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A fresh, empty folder under the system temp folder, named after the test, the process and a counter. The path is
/// canonical (macOS `/var` is a link to `/private/var`, and code under test reports canonical paths), and the folder is
/// removed with everything in it when dropped.
pub struct TempDir {
    /// The folder.
    pub path: PathBuf,
}

impl TempDir {
    /// Create the folder; `tag` names the test.
    pub fn new(tag: &str) -> TempDir {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let raw = std::env::temp_dir().join(format!("ccvcslib-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raw);
        std::fs::create_dir_all(&raw).expect("create temp dir");
        TempDir {
            path: std::fs::canonicalize(&raw).expect("canonical temp dir"),
        }
    }

    /// A path inside the folder.
    pub fn join(&self, rel: &str) -> PathBuf {
        self.path.join(rel)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
