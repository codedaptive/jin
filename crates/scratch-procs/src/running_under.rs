use std::path::Path;

#[cfg(unix)]
pub fn running_under(own: &Path, folder: &Path) -> Result<Vec<i32>, String> {
    let Some(folder) = crate::scratch_folder::scratch_folder(own, folder)? else { return Ok(Vec::new()) };
    let me = i32::try_from(std::process::id()).ok();
    let mut pids = crate::owned_pids(&crate::lsof_cwd::lsof_cwd(None)?, &folder);
    pids.retain(|&pid| Some(pid) != me);
    Ok(pids)
}

#[cfg(not(unix))]
pub fn running_under(_own: &Path, _folder: &Path) -> Result<Vec<i32>, String> {
    Err("process teardown is unix only".to_owned())
}
