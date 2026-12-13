//! Assemble the worktree or commit snapshot for a verb.
mod tool_copies;
use cjin_cases::JinConfig;
use cjin_config::config_from_text;
use cjin_evaluator::Evaluator;
use cjin_repo::Repository;
use cjin_repo_git::{git_lines, open_repo, read_tree, Git};
use cjin_store_db::store_path;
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

/// The context of the worktree holding the current folder. Err is the refusal message (exit 3) or, prefixed
/// `4:`, a failure of Jin itself.
pub(crate) fn open_context() -> Result<Context, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let config = load_config(&repo.top)?;
    let cjin_repo::Files { tracked, mut visible } = Git.files(&repo.top).map_err(|e| format!("4:{e}"))?;
    let state = state_dir(&repo.id)?;
    std::fs::create_dir_all(&state).map_err(|e| format!("4:{}: {e}", state.display()))?;
    let private = state.parent().unwrap_or(&state).canonicalize().map_err(|e| format!("4:{e}"))?;
    visible.retain(|p| !repo.top.join(p).starts_with(&private));
    let evaluator = Evaluator::with_visible(&repo.top, CommitTree::from_paths(visible.iter())).excluding(private);
    let tools = tool_copies::tool_copies(&state);
    Ok(Context { repo, config, tracked, visible, evaluator, state, tools })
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
    let state = state_dir(&repo.id)?;
    let evaluator = Evaluator::at_commit(&repo.top, tree);
    let visible = std::collections::BTreeSet::clone(&tracked);
    Ok(Context { repo, config, tracked, visible, evaluator, state, tools: None })
}

/// Private tools and caches sit beside the repository database.
fn state_dir(id: &str) -> Result<std::path::PathBuf, String> {
    let db = store_path(id).map_err(|e| format!("4:{e}"))?;
    db.parent().map(|p| p.join(id)).ok_or_else(|| "4:no state folder".into())
}
