use super::origin::Origin;
use super::rebase_dep_info::rebase_dep_info;
use super::skip::SKIP;
use super::Cargo;
use cjin_runner::{cache_choice, caches, is_ancestor, FILLING};
use std::{fs, io, path::Path};

impl Cargo<'_> {
    pub(super) fn fill_empty(&self, workspace: &Path, target: &Path, sha: &str) -> Option<String> {
        let filling = target.join(FILLING);
        if filling.exists() {
            clear(target).ok()?;
        }
        if has_build(target).ok()? {
            return None;
        }
        let top = self.ctx.evaluator.top();
        let dir = self.cache_dir(workspace);
        let names: Vec<_> = caches(&dir).into_iter().map(|(name, _)| name).collect();
        let chosen = cache_choice(sha, &names, &|a, b| is_ancestor(top, a, b))?;
        let source = dir.join(&chosen);
        let origin = Origin::read(&source).filter(|origin| origin.commit == chosen)?;
        fs::write(&filling, []).ok()?;
        if cjin_runner::clone_folder(&source, target, SKIP).is_ok()
            && matches!(has_build(target), Ok(true))
            && matches!(rebase_dep_info(target, &origin.top, &origin.target, top, target), Ok(true))
            && fs::remove_file(filling).is_ok()
        {
            return Some(chosen);
        }
        let _ = clear(target);
        None
    }
}

fn has_build(target: &Path) -> io::Result<bool> {
    for entry in fs::read_dir(target)? {
        let entry = entry?;
        if !reserved(&entry) && entry.file_name() != FILLING {
            return Ok(true);
        }
    }
    Ok(false)
}

fn clear(target: &Path) -> io::Result<()> {
    for entry in fs::read_dir(target)? {
        let entry = entry?;
        if reserved(&entry) || entry.file_name() == FILLING {
            continue;
        }
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    fs::remove_file(target.join(FILLING))
}

fn reserved(entry: &fs::DirEntry) -> bool {
    matches!(entry.file_name().to_str(), Some(".cjin-lock" | ".cjin-holder" | ".cjin-folder"))
}
