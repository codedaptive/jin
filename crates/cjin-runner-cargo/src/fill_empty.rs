use super::origin::Origin;
use super::rebase_dep_info::rebase_dep_info;
use super::rebuild_bin_exe_users::rebuild_bin_exe_users;
use super::reserved::reserved;
use super::reserved_names::RESERVED_NAMES;
use super::skip::SKIP;
use super::sources::Sources;
use super::Cargo;
use cjin_runner::{cache_choice, caches, is_ancestor};
use std::{fs, io, path::Path};

impl Cargo<'_> {
    pub(super) fn fill_empty(&self, workspace: &Path, target: &Path, sha: &str, end: Option<std::time::Instant>) -> Result<Option<(String, Option<Sources>)>, String> {
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let top = self.ctx.evaluator.top();
        let Some((chosen, source, origin)) = (|| {
            outputs.locks.get(&target.canonicalize().ok()?)?;
            if has_build(target).ok()? {
                return None;
            }
            let dir = self.cache_dir(workspace);
            let names: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
            let chosen = cache_choice(sha, &names, &|a, b| is_ancestor(top, a, b, end))?;
            let source = dir.join(&chosen);
            let origin = Origin::read(&source).filter(|origin| origin.commit == chosen)?;
            Some((chosen, source, origin))
        })() else {
            return Ok(None);
        };
        if cjin_runner::fill_marked(target, RESERVED_NAMES, || {
            cjin_runner::clone_folder(&source, target, SKIP).is_ok()
                && matches!(has_build(target), Ok(true))
                && matches!(rebase_dep_info(target, &origin.top, &origin.target, top, target), Ok(true))
                && rebuild_bin_exe_users(target).is_ok()
        }).map_err(|e| format!("4:{}: {e}", target.display()))? {
            Ok(Some((chosen, origin.sources)))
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
