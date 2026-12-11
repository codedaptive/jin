use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// One case's throwaway world: a unique folder under the system temp folder holding the repositories the case makes,
/// a home and a cargo home for the programs it runs, the cargo shim and the marks file. Dropping it removes the folder.
pub struct World {
    /// The world's folder, canonicalized and in its plain (non-verbatim) form, so paths compare with what ccjin and git
    /// print, and git, cmd and PowerShell accept it.
    pub root: PathBuf,
    /// HOME for every program the case runs: empty, so no user configuration reaches them.
    pub home: PathBuf,
    /// CARGO_HOME for every program the case runs: empty, so cargo writes nothing under the real home. The throwaway
    /// crates have no dependencies, so an empty cargo home builds offline.
    pub cargo_home: PathBuf,
    /// The file the cargo shim and the cases' check commands append their lines to ($CCJIN_ACCEPT_MARK).
    pub marks: PathBuf,
    /// A file a check command may write a process id into ($CCJIN_ACCEPT_PIDS); not made here.
    pub pids: PathBuf,
    /// The folder put first on the children's PATH; holds the cargo shim (see `install_cargo_shim`: `cargo`, a sh
    /// script, on unix; `cargo.cmd`, a batch file, on Windows).
    pub bin: PathBuf,
    /// The test process's HOME when the world was made: where the real ~/.rustup is.
    pub real_home: PathBuf,
}

/// Tells worlds made in the same nanosecond by one process apart.
static MADE: AtomicUsize = AtomicUsize::new(0);

impl World {
    pub fn new() -> World {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let n = MADE.fetch_add(1, Ordering::SeqCst);
        let made = env::temp_dir().join(format!("ccjin-accept-{}-{nanos}-{n}", std::process::id()));
        fs::create_dir_all(&made).unwrap_or_else(|e| panic!("make {}: {e}", made.display()));
        World::in_root(super::plain_path(fs::canonicalize(&made).unwrap_or(made)))
    }

    /// Fills `root`, an existing empty folder, as a world. The World owns `root` before anything is made in it, so a
    /// panic part way through drops it and its Drop removes `root`.
    pub(super) fn in_root(root: PathBuf) -> World {
        let world = World {
            home: root.join("home"),
            cargo_home: root.join("cargo-home"),
            marks: root.join("marks.txt"),
            pids: root.join("pids.txt"),
            bin: root.join("bin"),
            real_home: PathBuf::from(env::var_os("HOME").unwrap_or_default()),
            root,
        };
        for dir in [&world.home, &world.cargo_home, &world.bin] {
            fs::create_dir_all(dir).unwrap_or_else(|e| panic!("make {}: {e}", dir.display()));
        }
        fs::write(&world.marks, "").unwrap_or_else(|e| panic!("make {}: {e}", world.marks.display()));
        super::install_cargo_shim(&world.bin, std::path::Path::new(env!("CARGO")));
        world
    }
}

impl Drop for World {
    fn drop(&mut self) {
        // Only the folder this world made; a failure to remove it leaves a temp folder, never touches anything else.
        let _ = fs::remove_dir_all(&self.root);
    }
}
