//! covered_and_key: what one check of `ccjin run` reads before it starts, and its key (spec s8).
use super::keyed_cover::KeyedCover;
use checks::{Check, CheckIndex, Cover};
use receipts::{check_definition_hash_with_index, make_key, DefinitionHash};
use runners::FolderRead;
use std::path::Path;

/// The code `check` covers in the repository at `top`, its definition hash made with `index`, its key, and its
/// package cover's paths; or why the check is broken. The folder read is `before` when already made, and with None
/// is made here (`runners::read_folder`), a read that fails breaking the check. The covered code and the package
/// paths come from one answer over that read (`runners::covered_code_and_package_in`), so the key's hash and the
/// receipt's files rest on the same manifests, as they stood before the run; a package cover that cannot be resolved
/// breaks the check. The read is dropped as soon as that answer is made. `package` is Some only for a package cover.
pub(super) fn covered_and_key(
    check: &Check,
    index: &CheckIndex<'_>,
    top: &Path,
    before: Option<FolderRead>,
) -> Result<KeyedCover, String> {
    let folder = match before {
        Some(folder) => folder,
        None => runners::read_folder(top)?,
    };
    let (covered, paths) = runners::covered_code_and_package_in(&folder, check)?;
    drop(folder);
    let package = matches!(check.cover, Cover::Package(_)).then_some(paths);
    let definition = check_definition_hash_with_index(check, index);
    let key = make_key(&covered.hash, DefinitionHash::Hex(&definition))
        .map_err(|error| format!("ccjin cannot make this check's key: {error}"))?;
    Ok(KeyedCover { covered, definition, key, package })
}
