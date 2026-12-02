//! `package_from_run`: the package a cargo check's run command names with `-p`, `--package` or `--manifest-path`.

use crate::package_in_run::PackageInRun;
use crate::parent_folder::parent_folder;
use crate::resolve_path::resolve_path;
use crate::{Check, CoverError};

const FIX: &str = "name the package with `package`, or fix the command";

/// The package `check.run` names, read from its words after the program up to the first `--` (cargo passes what
/// follows to the test binaries): `-p X`, `--package X` and `--package=X` give the name; `--manifest-path X` and
/// `--manifest-path=X` give the manifest, `X` read from the check file's folder (commands run there) and returned
/// repository-relative. `None` when the command gives neither.
///
/// Unresolved, naming the check and ending with the fix: one of those options with no value (the last word before
/// the end or `--`, or an empty `=` value); two different names, or two different manifests (the same one twice is
/// one); a manifest path that is absolute, leaves the repository, or does not end in a file named `Cargo.toml`.
pub(crate) fn package_from_run(check: &Check) -> Result<Option<PackageInRun>, CoverError> {
    let unresolved = |what: String| CoverError::unresolved(format!("check `{}`: {what}: {FIX}", check.id));
    let mut name = None;
    let mut manifest = None;
    let mut words = check.run.iter().skip(1).take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        let (flag, inline) = word.split_once('=').map_or((word.as_str(), None), |(flag, value)| (flag, Some(value)));
        let names_package = matches!(flag, "-p" | "--package");
        if !names_package && flag != "--manifest-path" {
            continue;
        }
        let value = inline.or_else(|| words.next().map(String::as_str)).filter(|value| !value.is_empty());
        let Some(value) = value else {
            return Err(unresolved(format!("{flag} has no value")));
        };
        if names_package {
            keep(&mut name, value.to_owned(), "packages").map_err(&unresolved)?;
        } else {
            let path = manifest_in_repository(check, value).map_err(&unresolved)?;
            keep(&mut manifest, path, "manifests").map_err(&unresolved)?;
        }
    }
    Ok((name.is_some() || manifest.is_some()).then_some(PackageInRun { name, manifest }))
}

/// Sets `slot` to `value`, or says the command names two `what` when it already holds another.
fn keep(slot: &mut Option<String>, value: String, what: &str) -> Result<(), String> {
    match slot {
        Some(kept) if *kept != value => Err(format!("the command names two {what}, `{kept}` and `{value}`")),
        _ => {
            *slot = Some(value);
            Ok(())
        }
    }
}

/// `written`, read from the check file's folder, as the repository-relative path of a `Cargo.toml`.
fn manifest_in_repository(check: &Check, written: &str) -> Result<String, String> {
    // The offset `resolve_path` points at has no meaning in a command's words, so only its `what` is kept.
    let path = resolve_path(parent_folder(&check.file), written, false, 0)
        .map_err(|why| format!("--manifest-path {written}: {}", why.what))?;
    if path.rsplit('/').next() != Some("Cargo.toml") {
        return Err(format!("--manifest-path {written} names {path}, which is not a Cargo.toml"));
    }
    Ok(path)
}
