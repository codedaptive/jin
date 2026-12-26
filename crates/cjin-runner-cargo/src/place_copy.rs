use super::origin::Origin;
use super::rebase_dep_info::rebase_dep_info;
use super::skip::SKIP;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io, path::Path};

pub(super) fn place_copy(dir: &Path, origin: &Origin, dest: &Path) -> bool {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let temp = dir.join(format!(".tmp-{}-{nanos}", std::process::id()));
    let Ok(_lock) = cjin_runner::SiblingLock::take(&temp) else { return false };
    if fs::create_dir(&temp).is_err() {
        return false;
    }
    if publish(origin, &temp, dest).is_err() {
        procio::remove_entry(&temp, true);
        return false;
    }
    true
}

fn publish(origin: &Origin, temp: &Path, dest: &Path) -> io::Result<()> {
    cjin_runner::clone_folder(&origin.target, temp, SKIP)?;
    if !rebase_dep_info(temp, &origin.top, &origin.target, &origin.top, &origin.target)? {
        return Err(io::ErrorKind::InvalidData.into());
    }
    origin.write(temp)?;
    fs::rename(temp, dest)
}

#[cfg(test)]
#[path = "place_copy_tests.rs"]
mod tests;
