//! Assemble the worktree or commit snapshot for a verb.
mod tool_copies;
use cjin_cases::JinConfig;
use cjin_config::config_from_text;
use cjin_evaluator::Evaluator;
use cjin_repo::Repository;
use cjin_repo_git::{open_repo, Git};
use cjin_tree::CommitTree;
use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

/// The program owns the repository and machine state used by a verb.
pub(crate) struct Context {
    pub repo: cjin_repo::Repo,
    pub config: JinConfig,
    pub tracked: BTreeSet<String>,
    pub visible: BTreeSet<String>,
    pub evaluator: Evaluator,
    pub state_folder: PathBuf,
    pub state: PathBuf,
    pub tools: Option<PathBuf>,
}
/// The `jin.toml` at the top of the worktree (or the file `CJIN_CONFIG` names). Err with the cause and the fix: a missing file, a file in Jin 1's
/// form (`[[check]]`), a parse error, or a runner of a kind Jin 2.0 does not know.
pub(crate) fn load_config(top: &Path) -> Result<JinConfig, String> {
    // `CJIN_CONFIG` names another file, for a worker proving part of a repository on its own.
    let path = std::env::var_os("CJIN_CONFIG").map_or_else(|| top.join("jin.toml"), std::path::PathBuf::from);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("{}: {e}. Write a jin.toml with a [[runner]] table for each test runner.", path.display()))?;
    config_from_text(&text, &path)
}

/// The evaluator knows which test files run one case per process and which files outside the worktree are declared.
fn environments(config: &JinConfig, evaluator: Evaluator) -> Evaluator {
    evaluator.with_isolation(&config.feedback.per_case).with_outside(&config.outside)
}

/// The context of the worktree holding the current folder. Only errors marked `3:` are refusals. With `write`, the
/// state folder is made when missing and the traceable tool copies are linked into it; without, nothing is created
/// or changed (ruling 38: `prove --plan` and `proven`).
pub(crate) fn open_context(write: bool) -> Result<Context, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let config = load_config(&repo.top)?;
    let cjin_repo::Files { tracked, mut visible } = Git.files(&repo.top).map_err(|e| format!("4:{e}"))?;
    let state_folder = state_folder()?;
    let state = state_folder.join(&repo.id);
    if write {
        std::fs::create_dir_all(&state).map_err(|e| format!("4:{}: {e}", state.display()))?;
    }
    let private = state_folder.canonicalize().unwrap_or_else(|_| state_folder.clone());
    visible.retain(|p| !repo.top.join(p).starts_with(&private));
    let evaluator = Evaluator::with_visible(&repo.top, CommitTree::from_paths(visible.iter()), &tracked).excluding(private);
    let tools = if write { tool_copies::tool_copies(&state) } else { None };
    let evaluator = environments(&config, evaluator);
    Ok(Context { repo, config, tracked, visible, evaluator, state_folder, state, tools })
}

/// All caches and the database share the same state folder for this invocation.
pub(crate) fn state_folder() -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os("CJIN_STATE_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
    };
    base.map(|b| b.join("ccjin")).ok_or_else(|| "4:No home folder for the database; set CJIN_STATE_DIR.".into())
}
