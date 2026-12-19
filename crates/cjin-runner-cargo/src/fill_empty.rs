use super::origin::Origin;
use super::rebase_dep_info::rebase_dep_info;
use super::reserved::reserved;
use super::reserved_names::RESERVED_NAMES;
use super::skip::SKIP;
use super::Cargo;
use cjin_runner::{cache_choice, caches, commit_exists, is_ancestor};
use std::{fs, io, path::Path};

impl Cargo<'_> {
    pub(super) fn fill_empty(&self, workspace: &Path, target: &Path, sha: &str) -> Result<Option<String>, String> {
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let top = self.ctx.evaluator.top();
        let held = target.canonicalize().ok().is_some_and(|path| outputs.locks.get(&path).is_some());
        if !held || !matches!(has_build(target), Ok(false)) {
            return Ok(None);
        }
        let dir = self.cache_dir(workspace);
        let names: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
        let (chosen, gone) = cache_choice(sha, &names, &|name| commit_exists(top, name), &|a, b| is_ancestor(top, a, b))?;
        for name in &gone {
            cjin_runner::remove_folder(&dir, name);
        }
        let Some(chosen) = chosen else { return Ok(None) };
        let source = dir.join(&chosen);
        let Some(origin) = Origin::read(&source).filter(|origin| origin.commit == chosen) else { return Ok(None) };
        if cjin_runner::fill_marked(target, RESERVED_NAMES, || {
            cjin_runner::clone_folder(&source, target, SKIP).is_ok()
                && matches!(has_build(target), Ok(true))
                && matches!(rebase_dep_info(target, &origin.top, &origin.target, top, target), Ok(true))
        }).map_err(|e| format!("4:{}: {e}", target.display()))? {
            Ok(Some(chosen))
        } else {
            Ok(None)
        }
    }
}

fn has_build(target: &Path) -> io::Result<bool> {
    for entry in fs::read_dir(target)? {
        if !reserved(&entry?) {
            return Ok(true);
        }
    }
    Ok(false)
}
