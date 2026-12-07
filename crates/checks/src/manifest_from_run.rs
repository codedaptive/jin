//! `manifest_from_run`: the `Cargo.toml` a cargo check's run command names with `--manifest-path`.

use crate::manifest_file::MANIFEST_FILE;
use crate::parent_folder::parent_folder;
use crate::resolve_path::resolve_path;
use crate::run_options::run_options;
use crate::Check;

/// The repository-relative path of the manifest `check.run` names with `--manifest-path X` or `--manifest-path=X`
/// among its `run_options`, `X` read from the check file's folder (commands run there); `None` when it names none.
/// Whether git tracks the file is not looked at here.
///
/// Err, saying what is wrong with the command: an option of `run_options` with no value; two different manifests
/// (the same one twice is one); a path that is absolute, leaves the repository, or does not end in a file named
/// `Cargo.toml`. cargo refuses each, or reads a manifest outside the repository.
pub(crate) fn manifest_from_run(check: &Check) -> Result<Option<String>, String> {
    let mut kept: Option<String> = None;
    for (flag, value) in run_options(&check.run)? {
        let (true, Some(written)) = (flag == "--manifest-path", value) else {
            continue;
        };
        let path = manifest_in_repository(check, written)?;
        match &kept {
            Some(first) if *first != path => {
                return Err(format!("the command names two manifests, `{first}` and `{path}`"));
            }
            _ => kept = Some(path),
        }
    }
    Ok(kept)
}

/// `written`, read from the check file's folder, as the repository-relative path of a `Cargo.toml`.
fn manifest_in_repository(check: &Check, written: &str) -> Result<String, String> {
    // The offset `resolve_path` points at has no meaning in a command's words, so only its `what` is kept.
    let path = resolve_path(parent_folder(&check.file), written, false, 0)
        .map_err(|why| format!("--manifest-path {written}: {}", why.what))?;
    if path.rsplit('/').next() != Some(MANIFEST_FILE) {
        return Err(format!("--manifest-path {written} names {path}, which is not a Cargo.toml"));
    }
    Ok(path)
}

#[cfg(test)]
#[path = "manifest_from_run_tests.rs"]
mod manifest_from_run_tests;
