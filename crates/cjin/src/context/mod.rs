//! Assemble the worktree or commit snapshot for a verb.
mod tool_copies;
use cjin_cases::JinConfig;
use cjin_config::config_from_text;
use cjin_evaluator::Evaluator;
use cjin_repo::Repository;
use cjin_repo_git::{git_lines, open_repo, read_tree, Git};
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
fn load_config(top: &Path) -> Result<JinConfig, String> {
    // `CJIN_CONFIG` names another file, for a worker proving part of a repository on its own.
    let path = std::env::var_os("CJIN_CONFIG").map_or_else(|| top.join("jin.toml"), std::path::PathBuf::from);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("{}: {e}. Write a jin.toml with a [[runner]] table for each test runner.", path.display()))?;
    config_from_text(&text, &path)
}

/// Only the current runner declaration can identify a Python environment.
fn environments(config: &JinConfig, evaluator: Evaluator) -> Evaluator {
    let programs = config.runners.iter().filter(|r| r.kind == "pytest")
        .map(|r| (r.name.clone(), r.program.clone().unwrap_or_else(|| "python3".into())));
    evaluator.with_python(programs, &config.caller_env).with_isolation(&config.feedback.per_case)
}

/// The context of the worktree holding the current folder. Only errors marked `3:` are refusals.
pub(crate) fn open_context() -> Result<Context, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let config = load_config(&repo.top)?;
    let cjin_repo::Files { tracked, mut visible } = Git.files(&repo.top).map_err(|e| format!("4:{e}"))?;
    let state_folder = state_folder()?;
    let state = state_folder.join(&repo.id);
    std::fs::create_dir_all(&state).map_err(|e| format!("4:{}: {e}", state.display()))?;
    let private = state_folder.canonicalize().map_err(|e| format!("4:{e}"))?;
    visible.retain(|p| !repo.top.join(p).starts_with(&private));
    let evaluator = Evaluator::with_visible(&repo.top, CommitTree::from_paths(visible.iter()), &tracked).excluding(private);
    let tools = tool_copies::tool_copies(&state);
    let evaluator = environments(&config, evaluator);
    Ok(Context { repo, config, tracked, visible, evaluator, state_folder, state, tools })
}

/// The context of `commit` in the repository holding the current folder: that commit's `jin.toml`, its files as the
/// tracked set, and an evaluator of worktree rows against its tree (rows outside the worktree against this machine).
pub(crate) fn open_context_at(commit: &str) -> Result<Context, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let full = git_lines(&repo.top, &["rev-parse", "--verify", &format!("{commit}^{{commit}}")])
        .map_err(|e| format!("4:{commit} is not a commit here ({e})"))?;
    let full = full.first().cloned().unwrap_or_default();
    let text =
        git_lines(&repo.top, &["show", &format!("{full}:jin.toml")]).map_err(|e| format!("4:{commit} has no jin.toml ({e})"))?;
    let config = config_from_text(&text.join("\n"), Path::new(&format!("{commit}:jin.toml")))?;
    let tree = read_tree(&repo.top, &full)?;
    let tracked = tree.states.iter().filter(|(_, s)| s.as_str() != "d").map(|(p, _)| p.clone()).collect();
    let state_folder = state_folder()?;
    let state = state_folder.join(&repo.id);
    let evaluator = Evaluator::at_commit(&repo.top, tree);
    let visible = std::collections::BTreeSet::clone(&tracked);
    let evaluator = environments(&config, evaluator);
    Ok(Context { repo, config, tracked, visible, evaluator, state_folder, state, tools: None })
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
