//! The context of a commit, for `proven <commit>`.

use super::Context;
use crate::config::config_from_text;
use crate::repo::{git_lines, open_repo};
use crate::rows::{CommitTree, Evaluator};
use crate::store::store_path;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

/// The context of `commit` in the repository holding the current folder: that commit's `jin.toml`, its files as the
/// tracked set, and an evaluator of worktree rows against its tree (rows outside the worktree against this machine).
pub fn open_context_at(commit: &str) -> Result<Context, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let full = git_lines(&repo.top, &["rev-parse", "--verify", &format!("{commit}^{{commit}}")])
        .map_err(|e| format!("4:{commit} is not a commit here ({e})"))?;
    let full = full.first().cloned().unwrap_or_default();
    let text = git_lines(&repo.top, &["show", &format!("{full}:jin.toml")]).map_err(|e| format!("4:{commit} has no jin.toml ({e})"))?;
    let config = config_from_text(&text.join("\n"), Path::new(&format!("{commit}:jin.toml")))?;
    let tree = CommitTree::read(&repo.top, &full)?;
    let tracked = tree.states.iter().filter(|(_, s)| s.as_str() != "d").map(|(p, _)| p.clone()).collect();
    let db = store_path(&repo.id).map_err(|e| format!("4:{e}"))?;
    let state = db.parent().map(|p| p.join(&repo.id)).ok_or("4:no state folder")?;
    let evaluator = Evaluator::at_commit(&repo.top, tree);
    let visible = std::collections::BTreeSet::clone(&tracked);
    Ok(Context { repo, config, tracked, visible, evaluator, state, builds: Mutex::new(HashMap::new()), tools: None, watch: None, metadata: Mutex::new(HashMap::new()) })
}
