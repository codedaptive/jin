//! The invocation's context.

use super::CargoBuild;
use crate::config::{JinConfig, RunnerConfig};
use crate::repo::Repo;
use crate::rows::Evaluator;
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Mutex;

/// Everything a verb shares: `state` is Jin's own folder on this machine (bytecode cache, validated binaries).
pub struct Context {
    pub repo: Repo,
    pub config: JinConfig,
    pub tracked: BTreeSet<String>,
    /// Git's view of the worktree's files: tracked, and untracked but not ignored (a new file not added yet).
    pub visible: BTreeSet<String>,
    pub evaluator: Evaluator,
    pub state: PathBuf,
    pub builds: Mutex<HashMap<String, CargoBuild>>,
    /// A folder put first on every test's `PATH` (Jin's own program copies, when it has them).
    pub tools: Option<PathBuf>,
    /// The worktree's file events, while `prove` runs.
    pub watch: Option<crate::watch::Watch>,
    /// Each cargo workspace's metadata, read once.
    pub metadata: Mutex<HashMap<PathBuf, std::sync::Arc<serde_json::Value>>>,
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
