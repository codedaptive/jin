//! Shared facilities for local test processes and their input snapshots.
mod evaluator;
mod execute;
mod list_rows;
mod list_state;
mod path_state;
mod rows_from_reads;
mod version_of;
mod watch;
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_repo::Repo;
pub use evaluator::Evaluator;
pub use execute::{begin, changed_since, execute, Command};
pub use list_rows::list_rows;
pub use rows_from_reads::rows_from_reads;
use sha1::{Digest, Sha1};
use std::path::PathBuf;
pub use watch::Watch;

use std::collections::BTreeSet;

/// Everything a verb shares: `state` is Jin's own folder on this machine (bytecode cache, validated binaries).
pub struct Context {
    pub repo: Repo,
    pub config: JinConfig,
    pub tracked: BTreeSet<String>,
    /// Git's view of the worktree's files: tracked, and untracked but not ignored (a new file not added yet).
    pub visible: BTreeSet<String>,
    pub evaluator: Evaluator,
    pub state: PathBuf,
    pub tracer: Box<dyn cjin_tracer::Tracer>,
    /// A folder put first on every test's `PATH` (Jin's own program copies, when it has them).
    pub tools: Option<PathBuf>,
    /// The worktree's file events, while `prove` runs.
    pub watch: Option<Watch>,
}
impl Context {
    /// The runner named `name`.
    pub fn runner(&self, name: &str) -> Option<&RunnerConfig> {
        self.config.runners.iter().find(|r| r.name == name)
    }

    /// Jin's bytecode folder for Python (`PYTHONPYCACHEPREFIX`), so no cache is written in the worktree.
    pub fn pycache(&self) -> PathBuf {
        self.state.join("pycache")
    }

    /// The folder validated test binaries are copied to before they run.
    pub fn bin_dir(&self) -> PathBuf {
        self.state.join("bin")
    }
}

/// `<os>-<arch>`, as Rust names them (`macos-aarch64`).
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// The git blob id of `bytes`: the SHA-1 of `blob <length>\0` and the bytes, in hex, as `git hash-object` gives.
pub fn blob_id(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(format!("blob {}\0", bytes.len()).as_bytes());
    hasher.update(bytes);
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
