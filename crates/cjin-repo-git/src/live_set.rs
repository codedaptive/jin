use crate::git_lines::git_lines;
use crate::git_records::git_records;
use crate::live_folders::live_folders;
use cjin_repo::LiveSet;
use cjin_runner::RunFault;
use read_regular::{shape, PathKind, PathShape};
use std::path::Path;

pub(crate) fn live_set(top: &Path) -> Result<Option<LiveSet>, RunFault> {
    match read_live_set(top) {
        Ok(set) => Ok(Some(set)),
        Err(stop @ RunFault::Stopped(..)) => Err(stop),
        Err(RunFault::Failed(_)) => Ok(None),
    }
}

fn read_live_set(top: &Path) -> Result<LiveSet, RunFault> {
    let records = git_records(top, &["worktree", "list", "--porcelain", "-z"])?;
    let tips = git_lines(top, &["for-each-ref", "--format=%(objectname)", "refs/heads/"])?;
    let folders = live_folders(&records).into_iter().filter(|path| on_disk(path));
    let folders = folders.map(|path| {
        plain_path::canonical(&path, |e| PathKind::from(e) == PathKind::Absent).unwrap_or(path)
    });
    Ok(LiveSet {
        folders: folders.collect(),
        commits: tips.iter().map(|line| line.trim()).filter(|id| !id.is_empty()).map(str::to_owned).collect(),
    })
}

fn on_disk(path: &Path) -> bool {
    shape(path) != PathShape::Absent
}
