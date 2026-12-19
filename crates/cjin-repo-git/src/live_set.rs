use crate::git_lines::git_lines;
use crate::git_records::git_records;
use crate::live_folders::live_folders;
use cjin_repo::LiveSet;
use std::path::Path;

pub(crate) fn live_set(top: &Path) -> Result<Option<LiveSet>, String> {
    match read_live_set(top) {
        Ok(set) => Ok(Some(set)),
        Err(e) if cjin_runner::ended_by_stop(&e) => Err(e),
        Err(_) => Ok(None),
    }
}

fn read_live_set(top: &Path) -> Result<LiveSet, String> {
    let records = git_records(top, &["worktree", "list", "--porcelain", "-z"])?;
    let tips = git_lines(top, &["for-each-ref", "--format=%(objectname)", "refs/heads/"])?;
    let folders = live_folders(&records).into_iter();
    #[cfg(unix)]
    let folders = folders.filter_map(|path| path.canonicalize().ok());
    Ok(LiveSet {
        folders: folders.filter(|path| path.is_dir()).collect(),
        commits: tips.iter().map(|line| line.trim()).filter(|id| !id.is_empty()).map(str::to_owned).collect(),
    })
}
