use super::clear_target::clear_target;
use super::origin::Origin;
use super::rebase_dep_info::rebase_dep_info;
use super::reserved::reserved;
use super::skip::SKIP;
use super::Cargo;
use cjin_runner::{cache_choice, caches, is_ancestor, FILLING};
use std::{fs, io, path::Path};

impl Cargo<'_> {
    pub(super) fn fill_empty(&self, workspace: &Path, target: &Path, sha: &str) -> Option<String> {
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        outputs.locks.get(&target.canonicalize().ok()?)?;
        if has_build(target).ok()? {
            return None;
        }
        let top = self.ctx.evaluator.top();
        let dir = self.cache_dir(workspace);
        let names: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
        let chosen = cache_choice(sha, &names, &|a, b| is_ancestor(top, a, b))?;
        let source = dir.join(&chosen);
        let origin = Origin::read(&source).filter(|origin| origin.commit == chosen)?;
        let filling = target.join(FILLING);
        fs::write(&filling, []).ok()?;
        if cjin_runner::clone_folder(&source, target, SKIP).is_ok()
            && matches!(has_build(target), Ok(true))
            && matches!(rebase_dep_info(target, &origin.top, &origin.target, top, target), Ok(true))
            && fs::remove_file(filling).is_ok()
        {
            return Some(chosen);
        }
        let _ = clear_target(target);
        None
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
