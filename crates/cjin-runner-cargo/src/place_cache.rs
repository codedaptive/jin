use super::skip::SKIP;
use super::origin::Origin;
use super::rebase_dep_info::rebase_dep_info;
use super::Cargo;
use cjin_runner::{caches, commit_of, evicted};
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, path::Path};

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
            if let Err(error) = procio::remove_scratch_home(&temp) {
                let _ = writeln!(io::stderr(), "could not remove {}: {error}", temp.display());
            }
            return Ok(());
        }
        for name in evicted(&caches(&dir), 3) {
            if let Err(error) = procio::remove_folder(&dir, &name) {
                let _ = writeln!(io::stderr(), "could not remove {}: {error}", dir.join(&name).display());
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
