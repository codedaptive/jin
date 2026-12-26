use crate::git_read_error::git_read_error;
use crate::left_out_paths::LeftOutPaths;
use cjin_repo::Repository;
use std::path::Path;
use std::time::Instant;

pub(crate) fn sparse_paths(repo: &dyn Repository, top: &Path, within: Option<Instant>) -> (LeftOutPaths, Result<(), cjin_runner::RunFault>) {
    let mut paths = LeftOutPaths::default();
    let read = read_into(&mut paths, repo, top, within);
    (paths, read)
}

fn read_into(paths: &mut LeftOutPaths, repo: &dyn Repository, top: &Path, within: Option<Instant>) -> Result<(), cjin_runner::RunFault> {
    paths.left_out = repo.left_out_files(top).map_err(|e| git_read_error("4", e))?;
    crate::read_cut::read_cut("the left-out read", Instant::now(), within)?;
    paths.tracked = crate::tracked_files::tracked_files(repo, top, &paths.left_out).map_err(|e| git_read_error("4", e))?;
    paths.folders = crate::left_out_folders::left_out_folders(&paths.left_out, &paths.tracked);
    crate::read_cut::read_cut("the tracked read", Instant::now(), within)
}
