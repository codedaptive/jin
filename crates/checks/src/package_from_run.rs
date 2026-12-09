//! `package_from_run`: the package a cargo check's run command names with `-p`, `--package` or `--manifest-path`.

use crate::manifest_from_run::manifest_from_run;
use crate::package_in_run::PackageInRun;
use crate::run_options::run_options;
use crate::{Check, CoverError};

const FIX: &str = "name the package with `package`, or fix the command";

/// The package `check.run` names, read from its `run_options` (the words after the program up to the first `--`,
/// as cargo passes what follows to the test binaries): `-p X`, `--package X` and `--package=X` give the name;
/// the manifest is `manifest_from_run`'s. `None` when the command gives neither. `--exclude` is read only for whether
/// it has a value; its value is not used here, nor is any other option.
///
/// Unresolved, naming the check and ending with the fix: an option of `run_options` with no value (the last word
/// before the end or `--`, or an empty `=` value); two different names; and each error of `manifest_from_run` (two
/// different manifests, or a manifest path that is absolute, leaves the repository, or does not end in a file named
/// `Cargo.toml`).
pub(crate) fn package_from_run(check: &Check) -> Result<Option<PackageInRun>, CoverError> {
    let refused = |what: String| CoverError::unresolved(format!("check `{}`: {what}: {FIX}", check.id));
    let manifest = manifest_from_run(check).map_err(&refused)?;
    let mut name: Option<&str> = None;
    for (flag, value) in run_options(&check.run).map_err(&refused)? {
        let ("-p" | "--package", Some(value)) = (flag, value) else {
            continue;
        };
        match name {
            Some(kept) if kept != value => {
                return Err(refused(format!("the command names two packages, `{kept}` and `{value}`")));
            }
            _ => name = Some(value),
        }
    }
    Ok((name.is_some() || manifest.is_some()).then(|| PackageInRun { name: name.map(str::to_owned), manifest }))
}

#[cfg(test)]
#[path = "package_from_run_tests.rs"]
mod package_from_run_tests;
