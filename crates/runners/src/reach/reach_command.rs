//! `reach_command`: a check's command narrowed to the test files Tessera named (spec s13 `--reach`).

use std::path::Path;

use checks::Check;

use crate::run::reader_for;

/// The check's `run` words narrowed to run the test files `files` names, or None when the check's runner cannot run
/// that set, which tells cli to run the check whole. `files` are repository-relative and `/`-separated, as Tessera
/// prints them. The check's folder, where `run` starts, is the parent of `check.file` (the repository top when the
/// file is at the top); files under it are kept, made relative to it, and a file not under it is left out, since the
/// check's run cannot be running it. The kept set, possibly empty, goes to the runner's `reach_command`, which decides
/// what an empty set gives (cargo the targets it always runs, the others None). None also when the check has no runner
/// (a measure, drive or model, an unregistered runner), is a `command` check, or its runner has no `reach_command`
/// (swift, junit). The runner is also given the check's folder, absolute (`repo_root` joined with it), for cargo to
/// read the package there, and whether that folder is the repository top: cargo narrows a run that names a package
/// only at the top and only when it names the root's own package, since any other package named can lie where cargo
/// did not read it.
pub fn reach_command(check: &Check, files: &[String], repo_root: &Path) -> Option<Vec<String>> {
    let narrow = reader_for(check).ok()?.runner()?.reach_command?;
    let folder = check.file.rsplit_once('/').map(|(folder, _)| folder);
    let kept: Vec<String> = files
        .iter()
        .filter_map(|file| match folder {
            Some(folder) => file.strip_prefix(folder)?.strip_prefix('/').map(str::to_owned),
            None => Some(file.clone()),
        })
        .collect();
    let absolute = folder.map_or_else(|| repo_root.to_path_buf(), |folder| repo_root.join(folder));
    narrow(&check.run, &kept, &absolute, folder.is_none())
}
