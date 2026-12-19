use super::skip::SKIP;
use super::origin::Origin;
use super::rebase_dep_info::rebase_dep_info;
use super::Cargo;
use cjin_runner::{caches, commit_of, evicted};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io, path::Path};

impl Cargo<'_> {
    pub(super) fn place_cache(&self, workspace: &Path, target: &Path) -> Result<(), String> {
        let Some(base) = &self.base else { return Ok(()) };
        let top = self.ctx.evaluator.top();
        let commit = commit_of(top, base)?;
        let dir = self.cache_dir(workspace);
        let dest = dir.join(&commit);
        if dir.starts_with(target) {
            return Ok(());
        }
        cjin_runner::sweep_unplaced(&dir);
        if dest.exists() || fs::create_dir_all(&dir).is_err() {
            return Ok(());
        }
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let suffix = format!("{}-{nanos}", std::process::id());
        let temp = dir.join(format!(".tmp-{suffix}"));
        if fs::create_dir(&temp).is_err() {
            return Ok(());
        }
        let origin = Origin { commit, top: top.into(), target: target.into() };
        if publish(&origin, &temp, &dest).is_err() {
            let _ = fs::remove_dir_all(temp);
            return Ok(());
        }
        for name in evicted(&caches(&dir), 3) {
            let old = dir.join(format!(".old-{name}-{suffix}"));
            if fs::rename(dir.join(name), &old).is_ok() {
                let _ = fs::remove_dir_all(old);
            }
        }
        Ok(())
    }
}

fn publish(origin: &Origin, temp: &Path, dest: &Path) -> io::Result<()> {
    let _lock = cjin_runner::hold_copy(temp)?;
    cjin_runner::clone_folder(&origin.target, temp, SKIP)?;
    if !rebase_dep_info(temp, &origin.top, &origin.target, &origin.top, &origin.target)? {
        return Err(io::ErrorKind::InvalidData.into());
    }
    origin.write(temp)?;
    fs::rename(temp, dest)
}
