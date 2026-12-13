//! Opening an invocation's context.

use super::Context;
use crate::config::load_config;
use crate::repo::{open_repo, tracked_paths};
use crate::rows::{CommitTree, Evaluator};
use ccvcslib::{GitVcs, Vcs};
use crate::store::store_path;
use std::collections::HashMap;
use std::sync::Mutex;

/// The context of the worktree holding the current folder. Err is the refusal message (exit 3) or, prefixed
/// `4:`, a failure of Jin itself.
pub fn open_context() -> Result<Context, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let config = load_config(&repo.top)?;
    let tracked = tracked_paths(&repo.top).map_err(|e| format!("4:{e}"))?;
    let db = store_path(&repo.id).map_err(|e| format!("4:{e}"))?;
    let state = db.parent().map(|p| p.join(&repo.id)).ok_or("4:no state folder")?;
    std::fs::create_dir_all(&state).map_err(|e| format!("4:{}: {e}", state.display()))?;
    let untracked = GitVcs::default().untracked_entries(&repo.top).map_err(|e| format!("4:untracked files: {e}"))?;
    let untracked: Vec<String> = untracked.iter().map(|p| p.to_string_lossy().replace('\\', "/")).collect();
    let visible: std::collections::BTreeSet<String> = tracked.iter().cloned().chain(untracked.into_iter().filter(|p| !p.ends_with('/'))).collect();
    let evaluator = Evaluator::with_visible(&repo.top, CommitTree::from_paths(visible.iter()));
    let tools = super::tool_copies::tool_copies(&state);
    Ok(Context { repo, config, tracked, visible, evaluator, state, builds: Mutex::new(HashMap::new()), tools, watch: None, metadata: Mutex::new(HashMap::new()) })
}
