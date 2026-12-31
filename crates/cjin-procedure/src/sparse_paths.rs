use cjin_repo::Repository;
use std::collections::BTreeSet;
use std::path::Path;

type Paths = BTreeSet<String>;

pub(crate) fn sparse_paths(repo: &dyn Repository, top: &Path) -> Result<(Paths, Paths, Paths), String> {
    let left_out = repo.left_out_files(top).map_err(|e| crate::git_read_error::git_read_error("4", e))?;
    let tracked = crate::tracked_files::tracked_files(repo, top, &left_out)?;
    let folders = crate::left_out_folders::left_out_folders(&left_out, &tracked);
    Ok((left_out, tracked, folders))
}
